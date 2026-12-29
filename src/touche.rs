//! Touche Calculatrice du clavier. Windows lit le programme à ouvrir dans le registre de l'utilisateur :
//! Calco n'a pas besoin de tourner en arrière plan.
use std::path::Path;
use std::ptr::null_mut;
use windows_sys::Win32::System::Registry::*;

/// La touche 18 est la calculatrice dans la liste de Windows.
const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\AppKey\18";
const VALUE: &str = "ShellExecute";
/// Dit à Calco qu'il vient de cette touche : s'il est déjà ouvert, il passe devant.
pub const WORD: &str = "/TOUCHE";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn command(exe: &Path) -> String {
    format!("\"{}\" {WORD}", exe.display())
}
fn read(name: &str) -> Option<String> {
    let (mut buf, mut n) = ([0u16; 1024], 2048);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, wide(KEY).as_ptr(), wide(name).as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr().cast(), &mut n) };
    (r == 0).then(|| String::from_utf16_lossy(&buf[..(n as usize / 2).saturating_sub(1)]))
}

/// Vrai si la touche ouvre ce programme.
pub fn is_on(exe: &Path) -> bool {
    read(VALUE).is_some_and(|c| c.eq_ignore_ascii_case(&command(exe)))
}
pub fn set(exe: &Path, on: bool) {
    unsafe {
        if on {
            let c = wide(&command(exe));
            RegSetKeyValueW(HKEY_CURRENT_USER, wide(KEY).as_ptr(), wide(VALUE).as_ptr(), REG_SZ, c.as_ptr().cast(), c.len() as u32 * 2);
        } else if is_on(exe) {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(KEY).as_ptr(), wide(VALUE).as_ptr());
            // Une clé vide cacherait le réglage de Windows.
            if read("Association").is_none() {
                RegDeleteKeyW(HKEY_CURRENT_USER, wide(KEY).as_ptr());
            }
        }
    }
}
