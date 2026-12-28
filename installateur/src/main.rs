//! Installateur de Calco. Le même programme, sans paquet, est le désinstallateur.
//! /LANGUE fr, en ou es : impose une langue. /S : sans fenêtre. /D dossier : autre dossier. /RELANCER : rouvre Calco à la fin d'une mise à jour.
#![windows_subsystem = "windows"]

#[cfg(windows)]
mod travail;

#[cfg(not(windows))]
fn main() {
    eprintln!("L'installateur tourne sous Windows. Aperçu : cargo run --example captures");
}

#[cfg(windows)]
fn main() {
    std::process::exit(win::run());
}

#[cfg(windows)]
mod win {
    use crate::travail::{self, Fail, Job, wide};
    use calco_core::canvas::Fonts;
    use calco_core::langue::{self, tr};
    use pose::ecran::{Act, Facts, Page, Screen, backdrop};
    use pose::fond::{H, W};
    use pose::paquet::{self, Pack};
    use std::cell::RefCell;
    use std::mem::zeroed;
    use std::path::PathBuf;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    use std::sync::{Arc, Mutex};
    use std::time::Instant;
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::Com::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const VERSION: &str = env!("CARGO_PKG_VERSION");
    const CLASS: &str = "CalcoInstallateur";
    const FRAME: usize = 1;
    const WM_NEWS: u32 = WM_APP + 2;
    const WM_MOUSELEAVE: u32 = 0x02A3;

    /// Nouvelles du fil qui travaille.
    enum News {
        Step(f32, &'static str),
        End(Result<(), Fail>),
    }
    static NEWS: Mutex<Vec<News>> = Mutex::new(Vec::new());
    static CANCEL: AtomicBool = AtomicBool::new(false);

    struct App {
        screen: Screen,
        fonts: Fonts,
        pack: Option<Arc<Pack>>,
        folder: PathBuf,
        /// Un Calco était déjà là au lancement.
        had: bool,
        working: bool,
        base: Vec<u32>,
        dc: HDC,
        bmp: HBITMAP,
        bits: *mut u32,
        w: i32,
        h: i32,
        scale: f32,
        last: Instant,
        running: bool,
        tracking: bool,
    }

    thread_local! {
        static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    }
    /// Un message reçu pendant un autre traitement est ignoré sans planter.
    fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
        APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
    }

    impl App {
        /// Prépare le fond et l'image pour cette échelle.
        unsafe fn resize(&mut self, scale: f32) {
            self.scale = scale;
            (self.w, self.h) = ((W * scale).round() as i32, (H * scale).round() as i32);
            let n = (self.w * self.h) as usize;
            self.base = vec![0; n];
            backdrop(&mut self.base, self.w, self.h, scale, &self.fonts, self.screen.facts.uninstall);
            unsafe {
                if !self.dc.is_null() {
                    DeleteDC(self.dc);
                    DeleteObject(self.bmp);
                }
                self.dc = CreateCompatibleDC(null_mut());
                let mut bi: BITMAPINFO = zeroed();
                bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                bi.bmiHeader.biWidth = self.w;
                bi.bmiHeader.biHeight = -self.h;
                bi.bmiHeader.biPlanes = 1;
                bi.bmiHeader.biBitCount = 32;
                let mut bits = null_mut();
                self.bmp = CreateDIBSection(self.dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
                self.bits = bits.cast();
                SelectObject(self.dc, self.bmp);
            }
            self.screen.mark_all();
        }

        unsafe fn render(&mut self, hwnd: HWND) {
            unsafe {
                if self.bits.is_null() || !self.screen.is_dirty() {
                    return;
                }
                GdiFlush();
                let buf = std::slice::from_raw_parts_mut(self.bits, (self.w * self.h) as usize);
                let zones = self.screen.draw_changes(&self.base, buf, self.w, self.h, self.scale, &self.fonts);
                let size = SIZE { cx: self.w, cy: self.h };
                let src = POINT { x: 0, y: 0 };
                let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
                for [left, top, right, bottom] in zones {
                    let dirty = RECT { left, top, right, bottom };
                    let info = UPDATELAYEREDWINDOWINFO {
                        cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
                        hdcDst: null_mut(),
                        pptDst: null(),
                        psize: &size,
                        hdcSrc: self.dc,
                        pptSrc: &src,
                        crKey: 0,
                        pblend: &blend,
                        dwFlags: ULW_ALPHA,
                        prcDirty: &dirty,
                    };
                    UpdateLayeredWindowIndirect(hwnd, &info);
                }
            }
        }

        /// Le minuteur tourne seulement pendant une animation.
        unsafe fn wake(&mut self, hwnd: HWND) {
            if !self.running {
                self.running = true;
                self.last = Instant::now();
                unsafe { SetTimer(hwnd, FRAME, 10, None) };
            }
        }
        unsafe fn frame(&mut self, hwnd: HWND) {
            let dt = self.last.elapsed().as_secs_f32();
            self.last = Instant::now();
            let busy = self.screen.tick(dt);
            unsafe {
                self.render(hwnd);
                if !busy {
                    self.running = false;
                    KillTimer(hwnd, FRAME);
                }
            }
        }

        unsafe fn show(&mut self, hwnd: HWND, p: Page) {
            self.screen.show(p);
            unsafe {
                SetWindowTextW(hwnd, wide(self.screen.title()).as_ptr());
                self.wake(hwnd);
            }
        }

        /// Lance le travail dans son propre fil : la fenêtre ne fige jamais.
        unsafe fn start(&mut self, hwnd: HWND) {
            if self.working {
                return;
            }
            self.working = true;
            CANCEL.store(false, Relaxed);
            unsafe { self.show(hwnd, Page::Working) };
            let window = hwnd as usize;
            let (folder, pack) = (self.folder.clone(), self.pack.clone());
            let (desktop, start_menu, erase) = (self.screen.desktop, self.screen.start_menu, self.screen.erase);
            let language = langue::current();
            std::thread::spawn(move || {
                langue::set(language);
                let tell = |n| {
                    if let Ok(mut q) = NEWS.lock() {
                        q.push(n);
                    }
                    unsafe { PostMessageW(window as HWND, WM_NEWS, 0, 0) };
                };
                let step = |p, t| tell(News::Step(p, t));
                let r = match &pack {
                    Some(k) => travail::install(k, &Job { folder, version: VERSION, desktop, start_menu, cancel: &CANCEL, step: &step }),
                    None => travail::uninstall(&folder, erase, &step),
                };
                tell(News::End(r));
            });
        }

        unsafe fn news(&mut self, hwnd: HWND) {
            let all = NEWS.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
            for n in all {
                match n {
                    News::Step(p, _) if p < 0. => self.screen.lock(),
                    News::Step(p, t) => self.screen.set_progress(p, t),
                    News::End(r) => {
                        self.working = false;
                        match r {
                            Ok(()) => unsafe { self.show(hwnd, Page::Done) },
                            Err(Fail::Canceled) => unsafe {
                                DestroyWindow(hwnd);
                            },
                            Err(Fail::Because(why)) => {
                                let safe = self.had && self.folder.join(travail::CALCO).is_file();
                                unsafe { self.show(hwnd, Page::Failed(why, safe)) };
                            }
                        }
                    }
                }
            }
            unsafe { self.wake(hwnd) };
        }
    }

    fn launch(folder: &std::path::Path) {
        let _ = std::process::Command::new(folder.join(travail::CALCO)).current_dir(folder).spawn();
    }

    /// Renvoie le code de sortie : 0 si tout va bien, 1 en cas d'échec, 2 si l'installation est annulée.
    pub fn run() -> i32 {
        let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
        let has = |n: &str| args.iter().any(|a| a.eq_ignore_ascii_case(n));
        // Calco 1.2.0 lance la mise à jour avec les mots d'Inno Setup.
        let silent = has("/S") || has("/VERYSILENT") || has("/SILENT");
        let value = |n: &str| args.iter().position(|a| a.eq_ignore_ascii_case(n)).and_then(|i| args.get(i + 1)).cloned();
        let Ok(me) = std::env::current_exe() else { return 1 };
        // Pour les essais : /ECHELLE 200 dessine comme sur un écran réglé à 200 %.
        let scale = value("/ECHELLE").and_then(|s| s.parse().ok());
        // /LANGUE en : impose une langue.
        langue::set(value("/LANGUE").and_then(|c| langue::by_code(&c)).unwrap_or_else(travail::language));
        let pack = std::fs::read(&me).ok().and_then(paquet::open);

        if pack.is_none() {
            let Some(from) = value("/DEPUIS") else {
                // Lancé depuis le dossier de Calco. Ailleurs, c'est un installateur abîmé.
                if me.file_name().is_some_and(|n| n.eq_ignore_ascii_case(travail::UNINSTALLER)) {
                    return !travail::move_to_temp(&me, silent) as i32;
                }
                if !silent {
                    let (t, c) = (wide(tr::INSTALLER_ERROR_DAMAGED.t()), wide("Calco"));
                    unsafe { MessageBoxW(null_mut(), t.as_ptr(), c.as_ptr(), MB_ICONERROR) };
                }
                return 1;
            };
            let folder = PathBuf::from(from);
            if silent {
                return travail::uninstall(&folder, has("/REGLAGES"), &|_, _| {}).is_err() as i32;
            }
            return unsafe { window(None, folder, scale) };
        }

        // « /D dossier », ou « /D=dossier » comme avant, sans guillemets même avec des espaces.
        let joined = args.iter().position(|a| a.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("/D="))).map(|i| {
            let rest: Vec<&str> = args[i..].iter().map(String::as_str).take_while(|a| a.starts_with("/D=") || a.starts_with("/d=") || !a.starts_with('/')).collect();
            rest.join(" ")[3..].to_string()
        });
        let folder = value("/D")
            .or(joined)
            .filter(|f| !f.is_empty())
            .map(|f| travail::own_folder(f.trim_end_matches('\\').into()))
            .or_else(|| travail::installed().map(|i| i.0))
            .unwrap_or_else(travail::default_folder);
        if silent {
            let first = travail::installed().is_none();
            let job = Job { folder: folder.clone(), version: VERSION, desktop: first, start_menu: first, cancel: &CANCEL, step: &|_, _| {} };
            let ok = pack.is_some_and(|p| travail::install(&p, &job).is_ok());
            // Même après un échec : l'ancienne version est toujours là.
            if has("/RELANCER") {
                launch(&folder);
            }
            return !ok as i32;
        }
        unsafe { window(pack, folder, scale) }
    }

    unsafe fn window(pack: Option<Pack>, folder: PathBuf, scale: Option<u32>) -> i32 {
        unsafe {
            // Une seule fenêtre à la fois.
            CreateMutexW(null(), 0, wide("CalcoInstallation").as_ptr());
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let w = FindWindowW(wide(CLASS).as_ptr(), null());
                if !w.is_null() {
                    ShowWindow(w, SW_RESTORE);
                    SetForegroundWindow(w);
                    return 2;
                }
            }
            CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
            let before = travail::installed();
            let facts = Facts {
                uninstall: pack.is_none(),
                version: VERSION.into(),
                previous: before.as_ref().map(|b| b.1.clone()).filter(|v| !v.is_empty()),
                folder: folder.display().to_string(),
            };
            let mut screen = Screen::new(facts);
            let mut anim: i32 = 1;
            SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut anim).cast(), 0);
            screen.motion = anim != 0;
            if before.is_some() {
                screen.set_links(travail::has_link(true), travail::has_link(false));
            }

            let inst = GetModuleHandleW(null());
            let class = wide(CLASS);
            let icon = 1usize as *const u16;
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: 0,
                lpfnWndProc: Some(wndproc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: inst,
                hIcon: LoadImageW(inst, icon, IMAGE_ICON, 0, 0, LR_DEFAULTSIZE | LR_SHARED),
                hCursor: null_mut(),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: class.as_ptr(),
                hIconSm: null_mut(),
            };
            if RegisterClassExW(&wc) == 0 {
                return 1;
            }
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_APPWINDOW, class.as_ptr(), wide(screen.title()).as_ptr(), WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
                CW_USEDEFAULT, 0, 0, 0, null_mut(), null_mut(), inst, null(),
            );
            if hwnd.is_null() {
                return 1;
            }
            let dpi = scale.map_or_else(|| GetDpiForWindow(hwnd), |s| s * 96 / 100).clamp(96, 480);
            let small = GetSystemMetricsForDpi(SM_CXSMICON, dpi);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, LoadImageW(inst, icon, IMAGE_ICON, small, small, LR_SHARED) as isize);
            let mut app = App {
                screen,
                fonts: pose::fonts(),
                pack: pack.map(Arc::new),
                folder,
                had: before.is_some(),
                working: false,
                base: Vec::new(),
                dc: null_mut(),
                bmp: null_mut(),
                bits: null_mut(),
                w: 0,
                h: 0,
                scale: 1.,
                last: Instant::now(),
                running: false,
                tracking: false,
            };
            app.resize(fit(hwnd, dpi));
            place(hwnd, app.w, app.h);
            app.render(hwnd);
            APP.with(|a| *a.borrow_mut() = Some(app));
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
            let mut m: MSG = zeroed();
            while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            m.wParam as i32
        }
    }

    unsafe fn work_area(hwnd: HWND) -> RECT {
        unsafe {
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY), &mut mi);
            mi.rcWork
        }
    }
    /// Échelle de Windows, réduite si l'écran est trop petit.
    unsafe fn fit(hwnd: HWND, dpi: u32) -> f32 {
        let r = unsafe { work_area(hwnd) };
        let room = ((r.right - r.left) as f32 / W).min((r.bottom - r.top) as f32 / H).max(0.5);
        (dpi as f32 / 96.).min(room)
    }
    unsafe fn place(hwnd: HWND, w: i32, h: i32) {
        unsafe {
            let r = work_area(hwnd);
            SetWindowPos(hwnd, null_mut(), (r.left + r.right - w) / 2, (r.top + r.bottom - h) / 2, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }

    unsafe fn act(hwnd: HWND, a: Act) {
        unsafe {
            match a {
                Act::Minimize => {
                    ShowWindow(hwnd, SW_MINIMIZE);
                }
                Act::Close | Act::Cancel => {
                    let busy = with(|a| a.working).unwrap_or(false);
                    if busy {
                        // Le fil s'arrête, range ses fichiers, puis ferme la fenêtre. Trop tard : il finit.
                        CANCEL.store(true, Relaxed);
                    } else {
                        DestroyWindow(hwnd);
                    }
                }
                Act::Options => {
                    with(|a| a.show(hwnd, Page::Options));
                }
                Act::Back => {
                    with(|a| a.show(hwnd, Page::Welcome));
                }
                Act::Browse => {
                    let start = with(|a| a.folder.clone()).unwrap_or_default();
                    if let Some(f) = travail::choose_folder(hwnd, &start) {
                        with(|a| {
                            a.screen.set_folder(f.display().to_string());
                            a.folder = f;
                            a.wake(hwnd);
                        });
                    }
                }
                Act::Install | Act::Remove | Act::Retry => {
                    with(|a| a.start(hwnd));
                }
                Act::Launch => {
                    if let Some(f) = with(|a| a.folder.clone()) {
                        launch(&f);
                    }
                    DestroyWindow(hwnd);
                }
                Act::Desktop | Act::StartMenu | Act::Erase => {}
            }
        }
    }
    unsafe fn input(hwnd: HWND, f: impl FnOnce(&mut Screen) -> Option<Act>) {
        unsafe {
            let a = with(|a| {
                let r = f(&mut a.screen);
                a.wake(hwnd);
                r
            });
            if let Some(a) = a.flatten() {
                act(hwnd, a);
            }
        }
    }

    fn point(lp: LPARAM) -> (f32, f32) {
        let s = with(|a| a.scale).unwrap_or(1.);
        ((lp as i16) as f32 / s, ((lp >> 16) as i16) as f32 / s)
    }

    unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        unsafe {
            match msg {
                WM_TIMER if wp == FRAME => {
                    with(|a| a.frame(hwnd));
                }
                WM_NEWS => {
                    with(|a| a.news(hwnd));
                }
                WM_MOUSEMOVE => {
                    let (x, y) = point(lp);
                    with(|a| {
                        if !a.tracking {
                            a.tracking = true;
                            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
                            TrackMouseEvent(&mut t);
                        }
                        if a.screen.pointer_move(x, y) {
                            a.wake(hwnd);
                        }
                    });
                }
                WM_MOUSELEAVE => {
                    with(|a| {
                        a.tracking = false;
                        if a.screen.pointer_leave() {
                            a.wake(hwnd);
                        }
                    });
                }
                WM_SETCURSOR if lp as u16 == HTCLIENT as u16 => {
                    let hand = with(|a| a.screen.over()).unwrap_or(false);
                    SetCursor(LoadCursorW(null_mut(), if hand { IDC_HAND } else { IDC_ARROW }));
                    return 1;
                }
                WM_LBUTTONDOWN => {
                    let (x, y) = point(lp);
                    if with(|a| a.screen.is_drag_zone(x, y)) == Some(true) {
                        ReleaseCapture();
                        SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
                    } else {
                        SetCapture(hwnd);
                        input(hwnd, |s| {
                            s.pointer_down(x, y);
                            None
                        });
                    }
                }
                WM_LBUTTONUP => {
                    let (x, y) = point(lp);
                    ReleaseCapture();
                    input(hwnd, |s| s.pointer_up(x, y));
                }
                // Une touche gardée enfoncée ne valide pas deux écrans de suite.
                WM_KEYDOWN if lp & 1 << 30 != 0 && wp as u16 != VK_TAB => {}
                WM_KEYDOWN => match wp as u16 {
                    VK_RETURN => input(hwnd, |s| s.enter()),
                    VK_SPACE => input(hwnd, |s| s.space()),
                    VK_ESCAPE => input(hwnd, |s| Some(s.escape())),
                    VK_TAB => {
                        let back = GetKeyState(VK_SHIFT as i32) < 0;
                        input(hwnd, |s| {
                            s.tab(back);
                            None
                        });
                    }
                    _ => {}
                },
                WM_CLOSE => act(hwnd, Act::Close),
                WM_DPICHANGED => {
                    let scale = fit(hwnd, (wp & 0xffff) as u32);
                    with(|a| {
                        a.resize(scale);
                        place(hwnd, a.w, a.h);
                        a.render(hwnd);
                    });
                }
                WM_DESTROY => {
                    let done = with(|a| a.screen.page == Page::Done).unwrap_or(false);
                    let failed = with(|a| matches!(a.screen.page, Page::Failed(..))).unwrap_or(false);
                    PostQuitMessage(if done { 0 } else if failed { 1 } else { 2 });
                }
                _ => return DefWindowProcW(hwnd, msg, wp, lp),
            }
            0
        }
    }
}
