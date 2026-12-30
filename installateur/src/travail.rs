//! Installation et désinstallation. Rien n'est remplacé avant que tout soit écrit et vérifié.
use calco_core::{touche, veille};
use pose::paquet::Pack;
use std::ffi::{OsString, c_void};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::Com::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::GUID;

pub const CALCO: &str = "Calco.exe";
pub const UNINSTALLER: &str = "Desinstaller.exe";
const UPDATER: &str = "Calco-maj.exe";
/// Fichier en cours d'écriture, à côté de celui qu'il va remplacer.
const FRESH: &str = ".nouveau";
const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Calco";
/// Clé et fichiers de l'ancien installateur, fait avec Inno Setup.
const OLD_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Calco_is1";
const OLD_FILES: [&str; 3] = ["unins000.exe", "unins000.dat", "unins000.msg"];
const SETTINGS: &str = r"Software\Calco";
/// Calco garde son historique puis se ferme. Les versions 1.2.0 et avant ne connaissent pas ce message.
const WM_SAVE_AND_CLOSE: u32 = WM_APP + 1;

pub fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

pub enum Fail {
    /// Annulé par l'utilisateur.
    Canceled,
    /// Message en français.
    Because(String),
}
impl From<io::Error> for Fail {
    fn from(e: io::Error) -> Self {
        let code = e.raw_os_error().unwrap_or(0) as u32;
        Fail::Because(match code {
            ERROR_ACCESS_DENIED | ERROR_WRITE_PROTECT => "Windows refuse l’écriture dans ce dossier. Choisissez un autre dossier dans les options.".into(),
            ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION | ERROR_USER_MAPPED_FILE => BUSY.into(),
            ERROR_DISK_FULL | ERROR_HANDLE_DISK_FULL => "Il n’y a plus assez de place sur ce disque.".into(),
            ERROR_PATH_NOT_FOUND | ERROR_INVALID_NAME | ERROR_BAD_PATHNAME | ERROR_NOT_READY | ERROR_FILE_NOT_FOUND | ERROR_DIRECTORY => {
                "Ce dossier n’existe pas ou son nom n’est pas valable. Choisissez un autre dossier dans les options.".into()
            }
            _ => format!("Windows a renvoyé l’erreur {code}. Réessayez."),
        })
    }
}
const BUSY: &str = "Un fichier de Calco est encore utilisé. Fermez Calco, puis réessayez.";
const DAMAGED: &str = "Cet installateur est abîmé. Téléchargez le de nouveau.";

pub struct Job<'a> {
    pub folder: PathBuf,
    pub version: &'a str,
    pub desktop: bool,
    pub start_menu: bool,
    pub cancel: &'a AtomicBool,
    /// Progression entre 0 et 1, et étape en cours. Négatif : trop tard pour annuler.
    pub step: &'a dyn Fn(f32, &'static str),
}

fn sha256(data: &[u8]) -> [u8; 32] {
    let mut out = [0; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, null(), 0, data.as_ptr(), data.len() as u32, out.as_mut_ptr(), 32) };
    out
}

pub fn install(pack: &Pack, job: &Job) -> Result<(), Fail> {
    let done = put(pack, job);
    // La veille a été fermée le temps de l'échange. Elle reprend, même si l'installation a échoué.
    let exe = job.folder.join(CALCO);
    if veille::is_on(&exe) && exe.is_file() {
        veille::start(&exe);
    }
    done
}
fn put(pack: &Pack, job: &Job) -> Result<(), Fail> {
    let stop = || if job.cancel.load(Relaxed) { Err(Fail::Canceled) } else { Ok(()) };
    if pack.items.iter().all(|i| i.name != CALCO) {
        return Err(Fail::Because(DAMAGED.into()));
    }
    // Chaque octet compte trois fois : décompressé, écrit, puis envoyé au disque.
    let total = (pack.items.iter().map(|i| i.size).sum::<usize>() + pack.stub) as f32 * 3.0;
    let mut done = 0;
    let mut advance = |n: usize, what| {
        done += n;
        (job.step)(done as f32 / total * 0.9, what);
        !job.cancel.load(Relaxed)
    };

    // 1. Tout décompresser et vérifier avant de toucher au disque.
    let mut files: Vec<(&str, Vec<u8>)> = vec![(UNINSTALLER, pack.stub().to_vec())];
    for i in &pack.items {
        let data = pack.unpack(i, &mut |n| advance(n, "Vérification"));
        stop()?;
        let data = data.filter(|d| sha256(d) == i.sha256).ok_or_else(|| Fail::Because(DAMAGED.into()))?;
        files.push((&i.name, data));
    }
    // Calco.exe est remplacé en dernier.
    files.sort_by_key(|f| f.0 == CALCO);

    // 2. Écrire à côté des fichiers en place.
    let made = make_folder(&job.folder)?;
    let undo = || {
        for (n, _) in &files {
            let _ = fs::remove_file(job.folder.join(format!("{n}{FRESH}")));
        }
        // Seulement les dossiers créés ici, et seulement s'ils sont vides.
        for d in made.iter().rev() {
            let _ = fs::remove_dir(d);
        }
    };
    let mut write = || -> Result<(), Fail> {
        for (n, data) in &files {
            let mut f = File::create(job.folder.join(format!("{n}{FRESH}")))?;
            for part in data.chunks(65536) {
                f.write_all(part)?;
                advance(part.len(), "Copie des fichiers");
                stop()?;
            }
            f.sync_all()?;
            advance(data.len(), "Copie des fichiers");
            stop()?;
        }
        Ok(())
    };
    if let Err(e) = write() {
        undo();
        return Err(e);
    }

    // 3. Fermer Calco, puis attendre que Windows libère ses fichiers.
    (job.step)(0.91, "Fermeture de Calco");
    let free = close_calco(&job.folder) && files.iter().all(|(n, _)| wait_free(&job.folder.join(n), &|| job.cancel.load(Relaxed)));
    if let Err(e) = stop().and(if free { Ok(()) } else { Err(Fail::Because(BUSY.into())) }) {
        undo();
        return Err(e);
    }

    // 4. Échanger. Chaque échange est entier ou n'a pas lieu.
    (job.step)(-1.0, "Mise en place");
    for (n, _) in &files {
        if let Err(e) = replace(&job.folder.join(format!("{n}{FRESH}")), &job.folder.join(n)) {
            undo();
            return Err(e.into());
        }
    }

    // 5. Raccourcis et fiche Windows.
    (job.step)(0.95, "Raccourcis");
    let before = installed();
    let moved = before.as_ref().is_some_and(|(f, _)| !same_path(f, &job.folder));
    for (id, wanted) in [(&FOLDERID_Programs, job.start_menu), (&FOLDERID_Desktop, job.desktop)] {
        if let Some(link) = known_folder(id).map(|d| d.join("Calco.lnk")) {
            // Un raccourci déjà bon n'est pas touché : il garde sa place sur le bureau.
            if link.exists() && moved || wanted && !link.exists() {
                shortcut(&link, &job.folder.join(CALCO));
            }
        }
    }
    let size = files.iter().map(|f| f.1.len()).sum::<usize>() / 1024;
    register(job, size as u32)?;
    (job.step)(0.98, "Nettoyage");
    clean_temp();
    delete_key(OLD_KEY);
    for n in OLD_FILES {
        let _ = fs::remove_file(job.folder.join(n));
    }
    if let Some((old, _)) = before.filter(|_| moved) {
        // La touche Calculatrice suit Calco dans son nouveau dossier.
        if touche::is_on(&old.join(CALCO)) {
            touche::set(&job.folder.join(CALCO), true);
        }
        // La veille aussi. Celle de l'ancien dossier se ferme pour libérer son fichier.
        let watch = veille::is_on(&old.join(CALCO));
        close_windows(&old, veille::CLASS);
        if watch {
            veille::set(&job.folder.join(CALCO), true);
        }
        remove_files(&old);
    }
    (job.step)(1.0, "Terminé");
    Ok(())
}

/// Crée le dossier et renvoie ceux qui n'existaient pas.
fn make_folder(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut made: Vec<PathBuf> = dir.ancestors().take_while(|d| !d.exists()).map(Into::into).collect();
    made.reverse();
    fs::create_dir_all(dir)?;
    Ok(made)
}

fn replace(from: &Path, to: &Path) -> io::Result<()> {
    let (from, to) = (wide(from), wide(to));
    let start = Instant::now();
    loop {
        if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) } != 0 {
            return Ok(());
        }
        let e = io::Error::last_os_error();
        // Un antivirus peut lire le fichier un court instant.
        if start.elapsed() > Duration::from_secs(5) {
            return Err(e);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Vrai dès que le fichier peut être remplacé. Un programme ouvert refuse l'écriture.
fn wait_free(p: &Path, stop: &dyn Fn() -> bool) -> bool {
    let start = Instant::now();
    loop {
        match OpenOptions::new().access_mode(GENERIC_WRITE | DELETE).share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE).open(p) {
            Ok(_) => return true,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return true,
            Err(_) if stop() || start.elapsed() > Duration::from_secs(10) => return false,
            Err(_) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    let c = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.into()).to_string_lossy().to_lowercase();
    c(a) == c(b)
}

/// Demande à Calco et à sa veille de se fermer, comme un clic sur la croix. Ne les tue jamais.
fn close_calco(folder: &Path) -> bool {
    [veille::CLASS, "CalcoWindow"].into_iter().fold(true, |ok, class| close_windows(folder, class) && ok)
}
fn close_windows(folder: &Path, class: &str) -> bool {
    let target = folder.join(CALCO);
    let class = wide(class);
    let mut all = true;
    unsafe {
        let mut waiting = Vec::new();
        let mut w = null_mut();
        loop {
            w = FindWindowExW(null_mut(), w, class.as_ptr(), null());
            if w.is_null() {
                break;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(w, &mut pid);
            let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, 0, pid);
            if p.is_null() {
                continue;
            }
            let (mut name, mut n) = ([0u16; 1024], 1024);
            QueryFullProcessImageNameW(p, 0, name.as_mut_ptr(), &mut n);
            if same_path(Path::new(&OsString::from_wide(&name[..n as usize])), &target) {
                PostMessageW(w, WM_SAVE_AND_CLOSE, 0, 0);
                PostMessageW(w, WM_CLOSE, 0, 0);
                waiting.push(p);
            } else {
                CloseHandle(p);
            }
        }
        for p in waiting {
            all &= WaitForSingleObject(p, 8000) == WAIT_OBJECT_0;
            CloseHandle(p);
        }
    }
    all
}

pub fn known_folder(id: *const GUID) -> Option<PathBuf> {
    unsafe {
        let mut p = null_mut();
        let r = SHGetKnownFolderPath(id, 0, null_mut(), &mut p);
        let out = (r >= 0 && !p.is_null()).then(|| {
            let n = (0..).take_while(|&i| *p.add(i) != 0).count();
            PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(p, n)))
        });
        CoTaskMemFree(p.cast());
        out
    }
}
pub fn default_folder() -> PathBuf {
    let base = known_folder(&FOLDERID_LocalAppData).or_else(|| std::env::var_os("LOCALAPPDATA").map(Into::into)).unwrap_or_default();
    base.join("Programs").join("Calco")
}

/// Le raccourci du bureau, ou celui du menu Démarrer, existe.
pub fn has_link(desktop: bool) -> bool {
    known_folder(if desktop { &FOLDERID_Desktop } else { &FOLDERID_Programs }).is_some_and(|d| d.join("Calco.lnk").exists())
}

fn read_text(key: &str, name: &str) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut n = 2048;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr().cast(), &mut n) };
    (r == 0).then(|| String::from_utf16_lossy(&buf[..(n as usize / 2).saturating_sub(1)]))
}
fn write_value(key: &str, name: &str, kind: u32, data: &[u8]) -> bool {
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), kind, data.as_ptr().cast(), data.len() as u32) == 0 }
}
fn delete_key(key: &str) {
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, wide(key).as_ptr()) };
}

/// Dossier et version déjà en place.
pub fn installed() -> Option<(PathBuf, String)> {
    [UNINSTALL, OLD_KEY].into_iter().find_map(|k| {
        let dir = PathBuf::from(read_text(k, "InstallLocation").filter(|t| !t.is_empty())?.trim_end_matches('\\'));
        dir.join(CALCO).is_file().then(|| (dir, read_text(k, "DisplayVersion").unwrap_or_default()))
    })
}

fn register(job: &Job, size_kb: u32) -> Result<(), Fail> {
    let at = |n: &str| job.folder.join(n).display().to_string();
    let un = at(UNINSTALLER);
    let mut ok = true;
    for (name, value) in [
        ("DisplayName", "Calco".to_string()),
        ("DisplayIcon", at(CALCO)),
        ("DisplayVersion", job.version.to_string()),
        ("Publisher", "Lucas12346548".to_string()),
        ("InstallLocation", job.folder.display().to_string()),
        ("UninstallString", format!("\"{un}\"")),
        ("QuietUninstallString", format!("\"{un}\" /S")),
        ("URLInfoAbout", "https://github.com/Lucas12346548/Calco".to_string()),
    ] {
        let data: Vec<u8> = wide(&value).iter().flat_map(|c| c.to_le_bytes()).collect();
        ok &= write_value(UNINSTALL, name, REG_SZ, &data);
    }
    for (name, value) in [("EstimatedSize", size_kb), ("NoModify", 1), ("NoRepair", 1)] {
        ok &= write_value(UNINSTALL, name, REG_DWORD, &value.to_le_bytes());
    }
    if ok { Ok(()) } else { Err(Fail::Because("Windows refuse d’ajouter Calco à la liste des applications.".into())) }
}

/// Appelle la fonction numéro `N` d'un objet COM.
macro_rules! com {
    ($obj:expr, $n:literal, ($($t:ty),*), $($a:expr),*) => {{
        let o: *mut c_void = $obj;
        let f: unsafe extern "system" fn(*mut c_void $(, $t)*) -> i32 = std::mem::transmute(*(*(o as *const *const *const c_void)).add($n));
        f(o $(, $a)*)
    }};
}

const fn guid(a: u32, b: u16, c: u16, d: [u8; 8]) -> GUID {
    GUID { data1: a, data2: b, data3: c, data4: d }
}
const SHELL_LINK: GUID = guid(0x00021401, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const I_SHELL_LINK: GUID = guid(0x000214F9, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const I_PERSIST_FILE: GUID = guid(0x0000010B, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const FILE_DIALOG: GUID = guid(0xDC1C5A9C, 0xE88A, 0x4DDE, [0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7]);
const I_FILE_DIALOG: GUID = guid(0xD57C7288, 0xD4AD, 0x4768, [0xBE, 0x02, 0x9D, 0x96, 0x95, 0x32, 0xD9, 0x60]);
const I_SHELL_ITEM: GUID = guid(0x43826D1E, 0xE718, 0x42EE, [0xBC, 0x55, 0xA1, 0xE2, 0x61, 0xC3, 0x7B, 0xFE]);

fn shortcut(link: &Path, target: &Path) -> bool {
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let mut l = null_mut();
        if CoCreateInstance(&SHELL_LINK, null_mut(), CLSCTX_INPROC_SERVER, &I_SHELL_LINK, &mut l) < 0 {
            return false;
        }
        let (exe, dir, about) = (wide(target), wide(target.parent().unwrap_or(target)), wide("Calculatrice légère"));
        com!(l, 20, (*const u16), exe.as_ptr());
        com!(l, 9, (*const u16), dir.as_ptr());
        com!(l, 7, (*const u16), about.as_ptr());
        com!(l, 17, (*const u16, i32), exe.as_ptr(), 0);
        let mut f = null_mut();
        let mut ok = com!(l, 0, (*const GUID, *mut *mut c_void), &I_PERSIST_FILE, &mut f) >= 0;
        if ok {
            ok = com!(f, 6, (*const u16, i32), wide(link).as_ptr(), 1) >= 0;
            com!(f, 2, (),);
        }
        com!(l, 2, (),);
        ok
    }
}

/// Fenêtre de Windows pour choisir un dossier.
pub fn choose_folder(owner: HWND, start: &Path) -> Option<PathBuf> {
    unsafe {
        let mut d = null_mut();
        if CoCreateInstance(&FILE_DIALOG, null_mut(), CLSCTX_INPROC_SERVER, &I_FILE_DIALOG, &mut d) < 0 {
            return None;
        }
        com!(d, 9, (u32), 0x20 | 0x40);
        com!(d, 17, (*const u16), wide("Dossier d’installation de Calco").as_ptr());
        if let Some(near) = start.ancestors().find(|p| p.is_dir()) {
            let mut item = null_mut();
            if SHCreateItemFromParsingName(wide(near).as_ptr(), null_mut(), &I_SHELL_ITEM, &mut item) >= 0 {
                com!(d, 12, (*mut c_void), item);
                com!(item, 2, (),);
            }
        }
        let mut out = None;
        if com!(d, 3, (HWND), owner) >= 0 {
            let mut item = null_mut();
            if com!(d, 20, (*mut *mut c_void), &mut item) >= 0 {
                let mut p: *mut u16 = null_mut();
                if com!(item, 5, (i32, *mut *mut u16), 0x80058000u32 as i32, &mut p) >= 0 {
                    let n = (0..).take_while(|&i| *p.add(i) != 0).count();
                    out = Some(PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(p, n))));
                    CoTaskMemFree(p.cast());
                }
                com!(item, 2, (),);
            }
        }
        com!(d, 2, (),);
        out.map(own_folder)
    }
}
/// Calco a toujours son dossier à lui : la désinstallation ne touche à rien d'autre.
pub fn own_folder(p: PathBuf) -> PathBuf {
    if p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("Calco")) { p } else { p.join("Calco") }
}

/// Retire seulement les fichiers de Calco, puis le dossier s'il est vide.
fn remove_files(dir: &Path) -> bool {
    let mut ok = true;
    for n in [CALCO, UPDATER, UNINSTALLER].into_iter().chain(OLD_FILES) {
        let _ = fs::remove_file(dir.join(format!("{n}{FRESH}")));
        let p = dir.join(n);
        if p.exists() {
            ok &= wait_free(&p, &|| false) && fs::remove_file(&p).is_ok();
        }
    }
    let _ = fs::remove_dir(dir);
    ok
}

/// Fichiers laissés par les mises à jour, et l'historique si la personne efface ses réglages. Rien d'autre n'est touché dans ce dossier.
fn remove_downloads(dir: &Path, erase: bool) {
    for f in fs::read_dir(dir).into_iter().flatten().flatten() {
        let n = f.file_name().to_string_lossy().into_owned();
        if n.starts_with("historique.") && erase || n == "installation.log" || n.starts_with("Calco-") && n.ends_with("-Installateur.exe") {
            let _ = fs::remove_file(f.path());
        }
    }
    let _ = fs::remove_dir(dir);
}

pub fn uninstall(folder: &Path, erase: bool, step: &dyn Fn(f32, &'static str)) -> Result<(), Fail> {
    step(-1.0, "Fermeture de Calco");
    if !close_calco(folder) {
        return Err(Fail::Because(BUSY.into()));
    }
    step(0.3, "Fichiers");
    if !remove_files(folder) {
        return Err(Fail::Because(BUSY.into()));
    }
    step(0.6, "Raccourcis");
    for id in [&FOLDERID_Programs, &FOLDERID_Desktop] {
        if let Some(d) = known_folder(id) {
            let _ = fs::remove_file(d.join("Calco.lnk"));
        }
    }
    // Téléchargements des mises à jour.
    if let Some(d) = known_folder(&FOLDERID_LocalAppData) {
        remove_downloads(&d.join("Calco"), erase);
    }
    step(0.8, "Registre");
    touche::set(&folder.join(CALCO), false);
    veille::set(&folder.join(CALCO), false);
    delete_key(UNINSTALL);
    delete_key(OLD_KEY);
    if erase {
        delete_key(SETTINGS);
    }
    step(1.0, "Terminé");
    Ok(())
}

/// Un programme ne peut pas s'effacer lui même : une copie temporaire fait le travail.
/// Windows l'enlève avec les autres fichiers temporaires, ou la prochaine installation de Calco le fait.
pub fn move_to_temp(me: &Path, silent: bool) -> bool {
    clean_temp();
    let Some(dir) = me.parent() else { return false };
    let copy = std::env::temp_dir().join(format!("{TEMP_NAME}{}.exe", std::process::id()));
    if fs::copy(me, &copy).is_err() {
        return false;
    }
    let mut c = std::process::Command::new(&copy);
    c.arg("/DEPUIS").arg(dir).current_dir(std::env::temp_dir());
    if silent {
        c.arg("/S");
    }
    c.spawn().is_ok()
}
const TEMP_NAME: &str = "Calco-desinstallation-";
fn clean_temp() {
    for f in fs::read_dir(std::env::temp_dir()).into_iter().flatten().flatten() {
        if f.file_name().to_string_lossy().starts_with(TEMP_NAME) {
            let _ = fs::remove_file(f.path());
        }
    }
}
