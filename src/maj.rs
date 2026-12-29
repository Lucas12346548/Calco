//! Calco-maj.exe : tout ce qui touche à Internet. `taux` lit les taux de change. Le reste concerne les mises à jour : cherche une version sur GitHub, la télécharge et la contrôle.
//! `verifier` répond par son code de sortie et écrit les nouveautés. `installer` écrit sa progression,
//! puis lance l'installateur, qui ferme et relance Calco.
#![windows_subsystem = "windows"]

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    let code = match std::env::args().nth(1).as_deref() {
        Some("verifier") => win::check(),
        Some("installer") => win::install(),
        Some("taux") => win::rates(),
        _ => calco_core::version::FAILED,
    };
    std::process::exit(code as i32);
}

#[cfg(windows)]
mod win {
    use calco_core::units::Rates;
    use calco_core::version::{FAILED, OFFLINE, Sheet, UP_TO_DATE, is_newer, number, read_sheet};
    use std::ffi::c_void;
    use std::io::{Read, Write, stdout};
    use std::os::windows::fs::OpenOptionsExt;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Networking::WinHttp::*;
    use windows_sys::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};

    const REPO: &str = "/Lucas12346548/Calco/releases/";

    const GITHUB: &str = "github.com";
    const BANK: &str = "www.ecb.europa.eu";

    /// Le programme d'essai parle à un serveur local, le programme publié seulement à `host` en HTTPS.
    fn server(host: &'static str) -> Option<(&'static str, u16, u32)> {
        if cfg!(feature = "e2e") {
            let port = std::env::var("CALCO_ESSAI_PORT").ok()?.parse().ok()?;
            return Some(("127.0.0.1", port, 0));
        }
        Some((host, 443, WINHTTP_FLAG_SECURE))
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
    /// En cas d'échec, renvoie OFFLINE ou FAILED. `step` reçoit les octets déjà lus et peut tout arrêter.
    fn fetch(host: &'static str, path: &str, limit: usize, step: &mut dyn FnMut(usize) -> bool) -> Result<Vec<u8>, u32> {
        // Un Windows allégé peut ne plus avoir le proxy automatique : second essai en direct.
        match fetch_via(WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, host, path, limit, step) {
            Err(OFFLINE) => fetch_via(WINHTTP_ACCESS_TYPE_NO_PROXY, host, path, limit, step),
            r => r,
        }
    }

    fn fetch_via(access: u32, host: &'static str, path: &str, limit: usize, step: &mut dyn FnMut(usize) -> bool) -> Result<Vec<u8>, u32> {
        let (host, port, flags) = server(host).ok_or(FAILED)?;
        unsafe {
            let net = Handle::new(WinHttpOpen(wide("Calco").as_ptr(), access, null(), null(), 0)).ok_or(OFFLINE)?;
            WinHttpSetTimeouts(net.0, 8_000, 8_000, 30_000, 45_000);
            let conn = Handle::new(WinHttpConnect(net.0, wide(host).as_ptr(), port, 0)).ok_or(OFFLINE)?;
            let req = Handle::new(WinHttpOpenRequest(
                conn.0, wide("GET").as_ptr(), wide(path).as_ptr(), null(), null(), null(), flags,
            )).ok_or(OFFLINE)?;
            if WinHttpSendRequest(req.0, null(), 0, null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(req.0, null_mut()) == 0 {
                return Err(OFFLINE);
            }
            let (mut code, mut len) = (0u32, 4u32);
            let what = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
            if WinHttpQueryHeaders(req.0, what, null(), (&raw mut code).cast(), &mut len, null_mut()) == 0 || code != 200 {
                return Err(FAILED);
            }
            let (mut body, mut chunk) = (Vec::new(), vec![0u8; 16384]);
            loop {
                let mut n = 0;
                if WinHttpReadData(req.0, chunk.as_mut_ptr().cast(), chunk.len() as u32, &mut n) == 0 {
                    return Err(OFFLINE);
                }
                if n == 0 {
                    return Ok(body);
                }
                body.extend_from_slice(&chunk[..n as usize]);
                if body.len() > limit || !step(body.len()) {
                    return Err(FAILED);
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

    fn latest() -> Result<Sheet, u32> {
        let text = fetch(GITHUB, &format!("{REPO}latest/download/calco-update.txt"), 16384, &mut |_| true)?;
        std::str::from_utf8(&text).ok().and_then(read_sheet).ok_or(FAILED)
    }

    /// Écrit une ligne pour Calco. Faux si Calco s'est fermé.
    fn say(line: &str) -> bool {
        let mut o = stdout().lock();
        writeln!(o, "{line}").and_then(|_| o.flush()).is_ok()
    }

    pub fn check() -> u32 {
        let s = match latest() {
            Ok(s) => s,
            Err(e) => return e,
        };
        match number(&s.version) {
            Some(n) if is_newer(n) => {
                for n in &s.notes {
                    say(&format!("note={n}"));
                }
                n
            }
            Some(_) => UP_TO_DATE,
            None => FAILED,
        }
    }

    /// Taux du jour de la Banque centrale européenne, sur une ligne.
    pub fn rates() -> u32 {
        let text = match fetch(BANK, "/stats/eurofxref/eurofxref-daily.xml", 65536, &mut |_| true) {
            Ok(t) => t,
            Err(e) => return e,
        };
        match std::str::from_utf8(&text).ok().and_then(Rates::from_bank) {
            Some(line) if say(&format!("taux={line}")) => UP_TO_DATE,
            _ => FAILED,
        }
    }

    pub fn install() -> u32 {
        run_install().map_or(FAILED, |_| UP_TO_DATE)
    }

    fn run_install() -> Option<()> {
        let s = latest().ok()?;
        if !is_newer(number(&s.version)?) {
            return None;
        }
        let name = format!("Calco-{}-Installateur.exe", s.version);
        let mut shown = 0;
        let body = fetch(GITHUB, &format!("{REPO}download/v{}/{name}", s.version), s.size, &mut |n| {
            let p = n * 100 / s.size;
            let same = p == shown;
            shown = p;
            // Calco fermé pendant le téléchargement : on s'arrête là.
            same || say(&format!("P {p}"))
        }).ok()?;
        if body.len() != s.size || sha256(&body)? != s.sha256 {
            return None;
        }
        let folder = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Calco");
        // Les anciens téléchargements partent avant le nouveau.
        std::fs::create_dir_all(&folder).ok()?;
        for f in std::fs::read_dir(&folder).ok()?.flatten() {
            let n = f.file_name().to_string_lossy().into_owned();
            if n.starts_with("Calco-") && n.ends_with("-Installateur.exe") {
                let _ = std::fs::remove_file(f.path());
            }
        }
        let file = folder.join(&name);
        std::fs::write(&file, &body).ok()?;
        // Fichier gardé ouvert en lecture seule : personne ne peut le remplacer entre le contrôle et le lancement.
        let mut held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&file).ok()?;
        let mut again = Vec::new();
        held.read_to_end(&mut again).ok()?;
        if sha256(&again)? != s.sha256 || !say("P 100") {
            return None;
        }
        std::process::Command::new(&file).args(["/S", "/RELANCER"]).current_dir(&folder).spawn().ok()?;
        Some(())
    }
}
