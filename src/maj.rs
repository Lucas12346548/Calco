//! Calco-maj.exe : cherche une version sur GitHub, la télécharge et la contrôle.
//! `verifier` répond par son code de sortie. `installer` lance l'installateur, qui ferme puis relance Calco.
#![windows_subsystem = "windows"]

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    let code = match std::env::args().nth(1).as_deref() {
        Some("verifier") => win::check(),
        Some("installer") => win::install(),
        _ => calco_core::version::FAILED,
    };
    std::process::exit(code as i32);
}

#[cfg(windows)]
mod win {
    use calco_core::version::{FAILED, Sheet, UP_TO_DATE, is_newer, number, read_sheet};
    use std::ffi::c_void;
    use std::io::Read;
    use std::os::windows::fs::OpenOptionsExt;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Networking::WinHttp::*;
    use windows_sys::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};

    const REPO: &str = "/Lucas12346548/Calco/releases/";

    /// Le programme d'essai parle à un serveur local, le programme publié seulement à GitHub en HTTPS.
    fn server() -> Option<(&'static str, u16, u32)> {
        if cfg!(feature = "e2e") {
            let port = std::env::var("CALCO_ESSAI_PORT").ok()?.parse().ok()?;
            return Some(("127.0.0.1", port, 0));
        }
        Some(("github.com", 443, WINHTTP_FLAG_SECURE))
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    struct Handle(*mut c_void);
    impl Handle {
        fn new(h: *mut c_void) -> Option<Self> {
            (!h.is_null()).then_some(Self(h))
        }
    }
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }

    /// Certificats vérifiés par Windows, redirections suivies sans quitter le HTTPS.
    fn fetch(path: &str, limit: usize) -> Option<Vec<u8>> {
        // Un Windows allégé peut ne plus avoir le proxy automatique : second essai en direct.
        fetch_via(WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, path, limit)
            .or_else(|| fetch_via(WINHTTP_ACCESS_TYPE_NO_PROXY, path, limit))
    }

    fn fetch_via(access: u32, path: &str, limit: usize) -> Option<Vec<u8>> {
        let (host, port, flags) = server()?;
        unsafe {
            let net = Handle::new(WinHttpOpen(wide("Calco").as_ptr(), access, null(), null(), 0))?;
            WinHttpSetTimeouts(net.0, 8_000, 8_000, 30_000, 45_000);
            let conn = Handle::new(WinHttpConnect(net.0, wide(host).as_ptr(), port, 0))?;
            let req = Handle::new(WinHttpOpenRequest(
                conn.0, wide("GET").as_ptr(), wide(path).as_ptr(), null(), null(), null(), flags,
            ))?;
            if WinHttpSendRequest(req.0, null(), 0, null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(req.0, null_mut()) == 0 {
                return None;
            }
            let (mut code, mut len) = (0u32, 4u32);
            let what = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
            if WinHttpQueryHeaders(req.0, what, null(), (&raw mut code).cast(), &mut len, null_mut()) == 0 || code != 200 {
                return None;
            }
            let (mut body, mut chunk) = (Vec::new(), vec![0u8; 65536]);
            loop {
                let mut n = 0;
                if WinHttpReadData(req.0, chunk.as_mut_ptr().cast(), chunk.len() as u32, &mut n) == 0 {
                    return None;
                }
                if n == 0 {
                    return Some(body);
                }
                body.extend_from_slice(&chunk[..n as usize]);
                if body.len() > limit {
                    return None;
                }
            }
        }
    }

    fn sha256(data: &[u8]) -> Option<[u8; 32]> {
        let mut out = [0; 32];
        let r = unsafe {
            BCryptHash(BCRYPT_SHA256_ALG_HANDLE, null(), 0, data.as_ptr(), data.len() as u32, out.as_mut_ptr(), 32)
        };
        (r >= 0).then_some(out)
    }

    fn latest() -> Option<Sheet> {
        let text = fetch(&format!("{REPO}latest/download/calco-update.txt"), 4096)?;
        read_sheet(std::str::from_utf8(&text).ok()?)
    }

    pub fn check() -> u32 {
        match latest().and_then(|s| number(&s.version)) {
            Some(n) if is_newer(n) => n,
            Some(_) => UP_TO_DATE,
            None => FAILED,
        }
    }

    pub fn install() -> u32 {
        run_install().map_or(FAILED, |_| UP_TO_DATE)
    }

    fn run_install() -> Option<()> {
        let s = latest()?;
        if !is_newer(number(&s.version)?) {
            return None;
        }
        let name = format!("Calco-{}-Installateur.exe", s.version);
        let body = fetch(&format!("{REPO}download/v{}/{name}", s.version), s.size)?;
        if body.len() != s.size || sha256(&body)? != s.sha256 {
            return None;
        }
        let folder = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Calco");
        // Les anciens téléchargements partent avant le nouveau.
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).ok()?;
        let file = folder.join(&name);
        std::fs::write(&file, &body).ok()?;
        // Fichier gardé ouvert en lecture seule : personne ne peut le remplacer entre le contrôle et le lancement.
        let mut held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&file).ok()?;
        let mut again = Vec::new();
        held.read_to_end(&mut again).ok()?;
        if sha256(&again)? != s.sha256 {
            return None;
        }
        let log = format!("/LOG={}", folder.join("installation.log").display());
        std::process::Command::new(&file).args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/RELANCER", &log]).current_dir(&folder).spawn().ok()?;
        Some(())
    }
}
