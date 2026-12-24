#![windows_subsystem = "windows"]

#[cfg(not(windows))]
fn main() {
    eprintln!("Calco tourne sous Windows. Aperçu : cargo run --example apercu -- dossier");
}

#[cfg(windows)]
fn main() {
    win::run();
}

#[cfg(windows)]
mod win {
    use calco_core::canvas::{Canvas, Fonts};
    use calco_core::engine::map_char;
    use calco_core::ui::{Act, Effect, H, Ui, Update, W};
    use calco_core::version::{UP_TO_DATE, is_newer, label};
    use std::cell::RefCell;
    use std::mem::zeroed;
    use std::ptr::{null, null_mut};
    use std::process::{Child, Command};
    use std::time::{Instant, SystemTime};
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::DataExchange::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Memory::*;
    use windows_sys::Win32::System::Registry::*;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
    use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const FRAME: usize = 1;
    const IDLE: usize = 2;
    const SEARCH: usize = 3;
    const CHILD: usize = 4;
    const TIMEOUT: usize = 5;
    /// Une recherche au plus toutes les 6 heures, même si Calco est ouvert souvent.
    const SEARCH_EVERY: u32 = 6 * 3600;
    const CF_UNICODETEXT: u32 = 13;
    const WM_MOUSELEAVE: u32 = 0x02A3;

    /// Image mémoire de la fenêtre, partagée avec GDI.
    struct Surface {
        dc: HDC,
        bmp: HBITMAP,
        old: HGDIOBJ,
        bits: *mut u32,
        w: i32,
        h: i32,
    }

    impl Surface {
        unsafe fn new(w: i32, h: i32) -> Option<Self> {
            unsafe {
                let dc = CreateCompatibleDC(null_mut());
                let mut bi: BITMAPINFO = zeroed();
                bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                bi.bmiHeader.biWidth = w;
                bi.bmiHeader.biHeight = -h;
                bi.bmiHeader.biPlanes = 1;
                bi.bmiHeader.biBitCount = 32;
                let mut bits = null_mut();
                let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
                if bmp.is_null() || bits.is_null() {
                    DeleteDC(dc);
                    return None;
                }
                let old = SelectObject(dc, bmp);
                Some(Self { dc, bmp, old, bits: bits.cast(), w, h })
            }
        }
    }

    impl Drop for Surface {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.dc, self.old);
                DeleteObject(self.bmp);
                DeleteDC(self.dc);
            }
        }
    }

    struct App {
        ui: Ui,
        fonts: Fonts,
        surface: Option<Surface>,
        scale: f32,
        last: Instant,
        running: bool,
        tracking: bool,
        /// Calco-maj.exe en cours, et vrai s'il installe.
        child: Option<(Child, bool)>,
    }

    impl App {
        fn size(&self) -> (i32, i32) {
            ((W * self.scale).round() as i32, (H * self.scale).round() as i32)
        }

        unsafe fn render(&mut self, hwnd: HWND) {
            unsafe {
                let (w, h) = self.size();
                if self.surface.as_ref().is_none_or(|s| (s.w, s.h) != (w, h)) {
                    self.surface = None;
                    self.surface = Surface::new(w, h);
                }
                let Some(s) = &self.surface else { return };
                GdiFlush();
                let buf = std::slice::from_raw_parts_mut(s.bits, (w * h) as usize);
                self.ui.draw(&mut Canvas::new(buf, w, h, self.scale, &self.fonts));
                let size = SIZE { cx: w, cy: h };
                let src = POINT { x: 0, y: 0 };
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                UpdateLayeredWindow(hwnd, null_mut(), null(), &size, s.dc, &src, 0, &blend, ULW_ALPHA);
            }
        }

        /// Lance la boucle d'animation. Elle s'arrête seule, le processeur reste à 0 % au repos.
        unsafe fn wake(&mut self, hwnd: HWND) {
            unsafe {
                if !self.running {
                    self.running = true;
                    self.last = Instant::now();
                    KillTimer(hwnd, IDLE);
                    SetTimer(hwnd, FRAME, 10, None);
                }
                self.render(hwnd);
            }
        }

        unsafe fn frame(&mut self, hwnd: HWND) {
            unsafe {
                let dt = self.last.elapsed().as_secs_f32();
                self.last = Instant::now();
                let busy = self.ui.tick(dt);
                self.render(hwnd);
                if !busy {
                    self.running = false;
                    KillTimer(hwnd, FRAME);
                    SetTimer(hwnd, IDLE, 1500, None);
                }
            }
        }
    }

    thread_local! {
        static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    }

    /// Accès à l'état. Un message reçu pendant un autre traitement est ignoré sans planter.
    fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
        APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    /// Rend à Windows la mémoire de démarrage devenue inutile.
    unsafe fn trim() {
        unsafe {
            SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        }
    }

    pub fn run() {
        unsafe {
            let inst = GetModuleHandleW(null());
            let class = wide("CalcoWindow");
            let title = wide("Calco");
            let icon = 1usize as *const u16;
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: 0,
                lpfnWndProc: Some(wndproc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: inst,
                hIcon: LoadImageW(inst, icon, IMAGE_ICON, 0, 0, LR_DEFAULTSIZE | LR_SHARED),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: class.as_ptr(),
                hIconSm: null_mut(),
            };
            if RegisterClassExW(&wc) == 0 {
                return;
            }
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_APPWINDOW,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
                CW_USEDEFAULT, 0, 0, 0,
                null_mut(), null_mut(), inst, null(),
            );
            if hwnd.is_null() {
                return;
            }
            let dpi = GetDpiForWindow(hwnd).max(96);
            let small = GetSystemMetricsForDpi(SM_CXSMICON, dpi);
            let hsmall = LoadImageW(inst, icon, IMAGE_ICON, small, small, LR_SHARED);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, hsmall as isize);

            let mut ui = Ui::new();
            let mut anim: i32 = 1;
            SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut anim).cast(), 0);
            ui.motion = anim != 0;
            // La version sans installation n'a pas Calco-maj.exe : elle ne cherche rien.
            ui.set_theme(reg_get("Theme") as usize);
            let updates = updater().is_some();
            if updates {
                show_known(&mut ui);
            }
            let mut app = App {
                ui,
                fonts: Fonts::load(),
                surface: None,
                scale: dpi as f32 / 96.0,
                last: Instant::now(),
                running: false,
                tracking: false,
                child: None,
            };

            // Centre dans l'écran, sans jamais dépasser sa hauteur.
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY), &mut mi);
            let r = mi.rcWork;
            app.scale = fit_scale(app.scale, r);
            let (w, h) = app.size();
            SetWindowPos(hwnd, null_mut(), (r.left + r.right - w) / 2, (r.top + r.bottom - h) / 2, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
            app.render(hwnd);
            APP.with(|a| *a.borrow_mut() = Some(app));
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
            SetTimer(hwnd, IDLE, 1500, None);
            if updates {
                SetTimer(hwnd, SEARCH, 2500, None);
            }
            // Lance l'animation d'ouverture.
            with(|a| a.wake(hwnd));

            let mut m: MSG = zeroed();
            while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }

    fn updater() -> Option<std::path::PathBuf> {
        let p = std::env::current_exe().ok()?.with_file_name("Calco-maj.exe");
        p.is_file().then_some(p)
    }

    fn reg_get(name: &str) -> u32 {
        let (mut v, mut n) = (0u32, 4u32);
        unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER, wide("Software\\Calco").as_ptr(), wide(name).as_ptr(),
                RRF_RT_REG_DWORD, null_mut(), (&raw mut v).cast(), &mut n,
            );
        }
        v
    }
    fn reg_set(name: &str, v: u32) {
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER, wide("Software\\Calco").as_ptr(), wide(name).as_ptr(),
                REG_DWORD, (&raw const v).cast(), 4,
            );
        }
    }

    /// Affiche la version trouvée lors d'une recherche précédente.
    fn show_known(ui: &mut Ui) {
        let n = reg_get("Disponible");
        ui.set_update(if is_newer(n) { Update::Ready(label(n)) } else { Update::None });
    }

    fn start(a: &mut App, hwnd: HWND, installing: bool) {
        if a.child.is_some() {
            return;
        }
        let word = if installing { "installer" } else { "verifier" };
        match updater().and_then(|p| Command::new(p).arg(word).spawn().ok()) {
            Some(c) => {
                a.child = Some((c, installing));
                unsafe { SetTimer(hwnd, CHILD, 300, None) };
            }
            None if installing => a.ui.set_update(Update::Failed),
            None => {}
        }
    }

    fn now() -> u32 {
        SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs() as u32)
    }

    unsafe fn search(a: &mut App, hwnd: HWND) {
        let age = now().wrapping_sub(reg_get("Verification"));
        if age >= SEARCH_EVERY {
            start(a, hwnd, false);
        }
        // Vérifie de temps en temps si la fenêtre reste ouverte.
        unsafe { SetTimer(hwnd, SEARCH, 3600 * 1000, None) };
    }

    /// Lit la réponse de Calco-maj.exe quand il a fini.
    unsafe fn poll_child(a: &mut App, hwnd: HWND) {
        unsafe {
            let Some((c, installing)) = &mut a.child else {
                KillTimer(hwnd, CHILD);
                return;
            };
            let code = match c.try_wait() {
                Ok(None) => return,
                Ok(Some(s)) => s.code().unwrap_or(1) as u32,
                Err(_) => 1,
            };
            let installing = *installing;
            a.child = None;
            KillTimer(hwnd, CHILD);
            if installing {
                if code == UP_TO_DATE {
                    // L'installateur ferme Calco. S'il n'y arrive pas, le bouton revient.
                    SetTimer(hwnd, TIMEOUT, 60_000, None);
                } else {
                    a.ui.set_update(Update::Failed);
                }
            } else if code == UP_TO_DATE || code > 1000 {
                reg_set("Verification", now());
                reg_set("Disponible", code);
                show_known(&mut a.ui);
            }
            a.wake(hwnd);
        }
    }

    fn fit_scale(scale: f32, work: RECT) -> f32 {
        let room = (work.bottom - work.top) as f32 / H;
        if room > 0.3 { scale.min(room) } else { scale }
    }

    unsafe fn apply(hwnd: HWND, e: Effect) {
        unsafe {
            match e {
                Effect::None => {}
                Effect::Copy => {
                    if let Some(t) = with(|a| a.ui.clipboard_text()) {
                        set_clipboard(hwnd, &t);
                    }
                }
                Effect::Theme(i) => reg_set("Theme", i as u32),
                Effect::Update => {
                    with(|a| {
                        start(a, hwnd, true);
                        a.wake(hwnd);
                    });
                }
                Effect::Pin(on) => {
                    let after = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
                    SetWindowPos(hwnd, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                }
                Effect::Minimize => {
                    ShowWindow(hwnd, SW_MINIMIZE);
                }
                Effect::Close => {
                    PostMessageW(hwnd, WM_CLOSE, 0, 0);
                }
            }
        }
    }

    unsafe fn act(hwnd: HWND, f: impl FnOnce(&mut Ui) -> Effect) {
        unsafe {
            let e = with(|a| {
                let e = f(&mut a.ui);
                a.wake(hwnd);
                e
            });
            apply(hwnd, e.unwrap_or(Effect::None));
        }
    }

    unsafe fn set_clipboard(hwnd: HWND, t: &str) {
        unsafe {
            if OpenClipboard(hwnd) == 0 {
                return;
            }
            EmptyClipboard();
            let data = wide(&t.replace('−', "-"));
            let mem = GlobalAlloc(GMEM_MOVEABLE, data.len() * 2);
            if !mem.is_null() {
                let p = GlobalLock(mem) as *mut u16;
                if !p.is_null() {
                    std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
                    GlobalUnlock(mem);
                }
                if p.is_null() || SetClipboardData(CF_UNICODETEXT, mem).is_null() {
                    GlobalFree(mem);
                }
            }
            CloseClipboard();
        }
    }

    unsafe fn get_clipboard(hwnd: HWND) -> String {
        unsafe {
            let mut out = String::new();
            if OpenClipboard(hwnd) == 0 {
                return out;
            }
            let mem = GetClipboardData(CF_UNICODETEXT);
            if !mem.is_null() {
                let p = GlobalLock(mem) as *const u16;
                if !p.is_null() {
                    // 256 caractères suffisent pour un calcul.
                    let max = (GlobalSize(mem) / 2).min(256);
                    let s = std::slice::from_raw_parts(p, max);
                    let end = s.iter().position(|c| *c == 0).unwrap_or(max);
                    out = String::from_utf16_lossy(&s[..end]);
                    GlobalUnlock(mem);
                }
            }
            CloseClipboard();
            out
        }
    }

    fn point(lp: LPARAM) -> (f32, f32) {
        let s = with(|a| a.scale).unwrap_or(1.0);
        ((lp as i16) as f32 / s, ((lp >> 16) as i16) as f32 / s)
    }

    unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        unsafe {
            match msg {
                WM_TIMER if wp == FRAME => {
                    with(|a| a.frame(hwnd));
                }
                WM_TIMER if wp == IDLE => {
                    KillTimer(hwnd, IDLE);
                    trim();
                }
                WM_TIMER if wp == SEARCH => {
                    with(|a| search(a, hwnd));
                }
                WM_TIMER if wp == CHILD => {
                    with(|a| poll_child(a, hwnd));
                }
                WM_TIMER if wp == TIMEOUT => {
                    KillTimer(hwnd, TIMEOUT);
                    with(|a| {
                        a.ui.set_update(Update::Failed);
                        a.wake(hwnd);
                    });
                }
                WM_MOUSEMOVE => {
                    let (x, y) = point(lp);
                    with(|a| {
                        if !a.tracking {
                            a.tracking = true;
                            let mut t = TRACKMOUSEEVENT {
                                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                                dwFlags: TME_LEAVE,
                                hwndTrack: hwnd,
                                dwHoverTime: 0,
                            };
                            TrackMouseEvent(&mut t);
                        }
                        if a.ui.pointer_move(x, y) {
                            a.wake(hwnd);
                        }
                    });
                }
                WM_MOUSELEAVE => {
                    with(|a| {
                        a.tracking = false;
                        a.ui.pointer_leave();
                        a.wake(hwnd);
                    });
                }
                WM_LBUTTONDOWN => {
                    let (x, y) = point(lp);
                    if with(|a| a.ui.is_drag_zone(x, y)) == Some(true) {
                        ReleaseCapture();
                        SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
                    } else {
                        SetCapture(hwnd);
                        act(hwnd, |u| u.pointer_down(x, y));
                    }
                }
                WM_LBUTTONUP => {
                    let (x, y) = point(lp);
                    ReleaseCapture();
                    act(hwnd, |u| u.pointer_up(x, y));
                }
                WM_MOUSEWHEEL => {
                    let n = ((wp >> 16) as i16) as f32 / 120.0;
                    act(hwnd, |u| {
                        u.wheel(n);
                        Effect::None
                    });
                }
                WM_CHAR => {
                    let c = char::from_u32(wp as u32).unwrap_or('\0');
                    match c {
                        '\r' | '\n' | '=' => act(hwnd, |u| u.act(Act::Equals)),
                        '\u{8}' => act(hwnd, |u| u.act(Act::Back)),
                        '\u{1b}' => act(hwnd, |u| {
                            u.escape();
                            Effect::None
                        }),
                        '\u{3}' => act(hwnd, |u| u.copy()),
                        '\u{16}' => {
                            let t = get_clipboard(hwnd);
                            act(hwnd, |u| {
                                u.paste(&t);
                                Effect::None
                            });
                        }
                        't' | 'T' => act(hwnd, |u| u.act(Act::Themes)),
                        'h' | 'H' => act(hwnd, |u| u.act(Act::History)),
                        c => {
                            if let Some(k) = map_char(c) {
                                act(hwnd, |u| u.act(Act::Ch(k)));
                            }
                        }
                    }
                }
                WM_KEYDOWN => match wp as u16 {
                    VK_DELETE => act(hwnd, |u| u.act(Act::Clear)),
                    VK_F9 => act(hwnd, |u| u.act(Act::Sign)),
                    _ => {}
                },
                WM_SIZE => {
                    if wp == SIZE_MINIMIZED as usize {
                        trim();
                    }
                }
                WM_DPICHANGED => {
                    let r = &*(lp as *const RECT);
                    let mut mi: MONITORINFO = zeroed();
                    mi.cbSize = size_of::<MONITORINFO>() as u32;
                    GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mi);
                    SetWindowPos(hwnd, null_mut(), r.left, r.top, 0, 0, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOSIZE);
                    with(|a| {
                        a.scale = fit_scale((wp & 0xffff) as f32 / 96.0, mi.rcWork);
                        a.render(hwnd);
                    });
                }
                WM_DESTROY => PostQuitMessage(0),
                _ => return DefWindowProcW(hwnd, msg, wp, lp),
            }
            0
        }
    }
}
