//! « Remplacer celle de Windows ». Une copie invisible de Calco attend qu'une calculatrice de Windows passe devant,
//! la ferme et ouvre Calco. Rien n'est changé dans Windows : sans ce réglage, tout redevient comme avant.
use std::cell::RefCell;
use std::path::Path;
use std::process::Command;
use std::ptr::{null, null_mut};
use std::time::Instant;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Programmes ouverts avec la session de l'utilisateur.
const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE: &str = "Calco";
/// Lance la veille au lieu de la calculatrice.
pub const WORD: &str = "/VEILLE";
pub const CLASS: &str = "CalcoVeille";
/// Une application récente met un instant à remplir sa fenêtre : on regarde de nouveau, dix secondes au plus.
const AGAIN: usize = 1;
const TRIES: u32 = 600;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn command(exe: &Path) -> String {
    format!("\"{}\" {WORD}", exe.display())
}

/// Vrai si le réglage est actif pour ce programme.
pub fn is_on(exe: &Path) -> bool {
    let (mut buf, mut n) = ([0u16; 1024], 2048);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, wide(KEY).as_ptr(), wide(VALUE).as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr().cast(), &mut n) };
    r == 0 && String::from_utf16_lossy(&buf[..(n as usize / 2).saturating_sub(1)]).eq_ignore_ascii_case(&command(exe))
}
pub fn set(exe: &Path, on: bool) {
    unsafe {
        if on {
            let c = wide(&command(exe));
            RegSetKeyValueW(HKEY_CURRENT_USER, wide(KEY).as_ptr(), wide(VALUE).as_ptr(), REG_SZ, c.as_ptr().cast(), c.len() as u32 * 2);
            start(exe);
        } else if is_on(exe) {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(KEY).as_ptr(), wide(VALUE).as_ptr());
            stop();
        }
    }
}
fn find() -> HWND {
    unsafe { FindWindowW(wide(CLASS).as_ptr(), null()) }
}
/// Lance la veille si elle ne tourne pas déjà.
pub fn start(exe: &Path) {
    if find().is_null() {
        let _ = Command::new(exe).arg(WORD).spawn();
    }
}
fn stop() {
    let w = find();
    if !w.is_null() {
        unsafe { PostMessageW(w, WM_CLOSE, 0, 0) };
    }
}

#[derive(PartialEq)]
enum Kind {
    Calculator,
    /// La fenêtre d'une application récente est encore vide.
    NotYet,
    Other,
}

unsafe fn class_of(w: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(w, b.as_mut_ptr(), 64) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}
unsafe fn exe_of(w: HWND) -> String {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(w, &mut pid);
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() {
            return String::new();
        }
        let (mut b, mut n) = ([0u16; 1024], 1024);
        let ok = QueryFullProcessImageNameW(p, 0, b.as_mut_ptr(), &mut n) != 0;
        CloseHandle(p);
        if ok { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() }
    }
}
unsafe fn kind(w: HWND) -> Kind {
    unsafe {
        let class = class_of(w);
        let mut inner = w;
        // Windows met les applications récentes dans une fenêtre à lui. L'application est à l'intérieur.
        if class == "ApplicationFrameWindow" {
            inner = FindWindowExW(w, null_mut(), wide("Windows.UI.Core.CoreWindow").as_ptr(), null());
            if inner.is_null() {
                return Kind::NotYet;
            }
        }
        match crate::calculatrices::known(&class, &exe_of(inner)) {
            true if class == "Windows.UI.Core.CoreWindow" => Kind::NotYet,
            true => Kind::Calculator,
            false => Kind::Other,
        }
    }
}

struct Watch {
    window: HWND,
    tries: u32,
    /// Calculatrices déjà ouvertes au départ : elles restent.
    spared: Vec<HWND>,
    last: Option<Instant>,
}
thread_local! {
    static WATCH: RefCell<Watch> = const { RefCell::new(Watch { window: null_mut(), tries: 0, spared: Vec::new(), last: None }) };
}

unsafe fn look(first: bool) {
    unsafe {
        let w = GetForegroundWindow();
        let k = if w.is_null() { Kind::Other } else { kind(w) };
        let (me, wait, go) = WATCH.with(|s| {
            let mut s = s.borrow_mut();
            s.tries = if first { 0 } else { s.tries + 1 };
            let go = k == Kind::Calculator && !s.spared.contains(&w);
            // Une seule ouverture peut faire passer plusieurs fenêtres devant.
            let open = go && s.last.is_none_or(|t| t.elapsed().as_millis() > 700);
            if open {
                s.last = Some(Instant::now());
            }
            (s.window, k == Kind::NotYet && s.tries < TRIES, go.then_some(open))
        });
        if wait {
            SetTimer(me, AGAIN, 15, None);
        } else {
            KillTimer(me, AGAIN);
        }
        if let Some(open) = go {
            // Une calculatrice lancée en administrateur refuse ce message : elle reste ouverte.
            if PostMessageW(w, WM_CLOSE, 0, 0) != 0 && open {
                replace(w);
            }
        }
    }
}
unsafe fn replace(old: HWND) {
    unsafe {
        if class_of(old) != "ApplicationFrameWindow" {
            ShowWindowAsync(old, SW_HIDE);
        }
        AllowSetForegroundWindow(ASFW_ANY);
        if let Ok(exe) = std::env::current_exe() {
            let _ = Command::new(exe).arg(crate::touche::WORD).spawn();
        }
    }
}

unsafe extern "system" fn on_front(_: HWINEVENTHOOK, _: u32, _: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object == OBJID_WINDOW {
        unsafe { look(true) };
    }
}
unsafe extern "system" fn wndproc(w: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TIMER => look(false),
            WM_DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(w, msg, wp, lp),
        }
        0
    }
}
unsafe extern "system" fn spare(w: HWND, _: LPARAM) -> i32 {
    unsafe {
        // Windows garde parfois sa calculatrice prête mais cachée : celle là n'est pas ouverte.
        let mut hidden = 0u32;
        DwmGetWindowAttribute(w, DWMWA_CLOAKED as u32, (&raw mut hidden).cast(), 4);
        if IsWindowVisible(w) != 0 && hidden == 0 && kind(w) == Kind::Calculator {
            WATCH.with(|s| s.borrow_mut().spared.push(w));
        }
        1
    }
}

/// Attend sans rien faire. Windows réveille la veille seulement quand une fenêtre passe devant.
pub fn run() {
    let class = wide(CLASS);
    unsafe {
        // Une seule veille, même si deux programmes la lancent au même instant. Windows rend ce nom à la fin du programme.
        CreateMutexW(null(), 0, class.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        let inst = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(wndproc);
        wc.hInstance = inst;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        let w = CreateWindowExW(WS_EX_TOOLWINDOW, class.as_ptr(), class.as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), inst, null());
        if w.is_null() {
            return;
        }
        WATCH.with(|s| s.borrow_mut().window = w);
        EnumWindows(Some(spare), 0);
        SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, null_mut(), Some(on_front), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&m);
        }
    }
}
