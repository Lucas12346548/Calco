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
    use calco_core::ui::{Act, Effect, H, Net, Phase, Prefs, Ui, W};
    use calco_core::units::Rates;
    use calco_core::{notes, touche};
    use calco_core::version::{CURRENT, FAILED, OFFLINE, UP_TO_DATE, is_newer, label, number};
    use std::cell::RefCell;
    use std::io::{BufRead, BufReader};
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::mem::zeroed;
    use std::ptr::{null, null_mut};
    use std::process::{Command, Stdio};
    use std::sync::Mutex;
    use std::time::{Instant, SystemTime};
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::DataExchange::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Memory::*;
    use windows_sys::Win32::System::Registry::*;
    use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
    use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    /// Tourne seulement pendant une animation.
    const FRAME: usize = 1;
    /// Une seule fois, après le lancement d'un installateur.
    const TIMEOUT: usize = 2;
    /// L'installateur demande à Calco de garder l'historique puis de se fermer.
    const WM_SAVE_AND_CLOSE: u32 = WM_APP + 1;
    /// Calco-maj.exe a répondu : voir NEWS.
    const WM_NEWS: u32 = WM_APP + 2;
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
    }

    impl App {
        fn size(&self) -> (i32, i32) {
            ((W * self.scale).round() as i32, (H * self.scale).round() as i32)
        }

        /// Redessine les zones qui ont changé et n'envoie qu'elles à Windows.
        unsafe fn render(&mut self, hwnd: HWND) {
            unsafe {
                if !self.ui.is_dirty() {
                    return;
                }
                let (w, h) = self.size();
                if self.surface.as_ref().is_none_or(|s| (s.w, s.h) != (w, h)) {
                    self.surface = None;
                    self.surface = Surface::new(w, h);
                }
                let Some(s) = &self.surface else { return };
                GdiFlush();
                let buf = std::slice::from_raw_parts_mut(s.bits, (w * h) as usize);
                let zones = self.ui.draw_changes(&mut Canvas::new(buf, w, h, self.scale, &self.fonts));
                let size = SIZE { cx: w, cy: h };
                let src = POINT { x: 0, y: 0 };
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                for [left, top, right, bottom] in zones {
                    let dirty = RECT { left, top, right, bottom };
                    let info = UPDATELAYEREDWINDOWINFO {
                        cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
                        hdcDst: null_mut(),
                        pptDst: null(),
                        psize: &size,
                        hdcSrc: s.dc,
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

        /// Lance les images d'une animation. Elles s'arrêtent seules : sans animation, aucun minuteur ne tourne.
        unsafe fn wake(&mut self, hwnd: HWND) {
            unsafe {
                if IsIconic(hwnd) != 0 || IsWindowVisible(hwnd) == 0 {
                    self.sleep(hwnd);
                } else if !self.running {
                    self.running = true;
                    self.last = Instant::now();
                    SetTimer(hwnd, FRAME, 10, None);
                }
            }
        }

        unsafe fn frame(&mut self, hwnd: HWND) {
            unsafe {
                let dt = self.last.elapsed().as_secs_f32();
                self.last = Instant::now();
                let busy = self.ui.tick(dt);
                self.render(hwnd);
                if !busy {
                    self.stop(hwnd);
                }
            }
        }

        /// Coupe le minuteur et rend l'image de travail. Windows garde ce qui est affiché.
        unsafe fn stop(&mut self, hwnd: HWND) {
            self.running = false;
            self.surface = None;
            unsafe { KillTimer(hwnd, FRAME) };
        }

        /// Fenêtre réduite ou cachée : rien n'est dessiné.
        unsafe fn sleep(&mut self, hwnd: HWND) {
            self.ui.finish();
            unsafe { self.stop(hwnd) };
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

    pub fn run() {
        unsafe {
            let inst = GetModuleHandleW(null());
            let class = wide("CalcoWindow");
            // Touche Calculatrice du clavier : un Calco déjà ouvert passe devant.
            if std::env::args().any(|a| a == touche::WORD) {
                let open = FindWindowW(class.as_ptr(), null());
                if !open.is_null() {
                    if IsIconic(open) != 0 {
                        ShowWindow(open, SW_RESTORE);
                    }
                    SetForegroundWindow(open);
                    return;
                }
            }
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

            let fonts = Fonts::load();
            let mut ui = Ui::new();
            ui.set_system_motion(windows_animates());
            ui.set_prefs(read_prefs(), windows_is_light());
            if let Some(f) = history_file() {
                if let Ok(t) = std::fs::read_to_string(&f) {
                    ui.import_history(&t);
                    let _ = std::fs::remove_file(f);
                }
            }
            // La version sans installation n'a pas Calco-maj.exe : elle ne cherche rien.
            let updates = updater().is_some();
            if updates {
                ui.set_can_update(true);
                ui.set_checked(local_date(reg_get("Verification", 0)));
                let known = reg_get("Disponible", 0);
                if is_newer(known) {
                    ui.set_news(&label(known), &[], &fonts);
                }
            }
            if let Some(r) = reg_text("Taux").and_then(|t| Rates::read(&t)) {
                ui.set_rates(r);
            }
            if !updates {
                ui.set_net(Net::Never);
            }
            let auto = ui.prefs().auto;
            ui.show_notes(&unread_notes());
            let mut app = App {
                ui,
                fonts,
                surface: None,
                scale: dpi as f32 / 96.0,
                last: Instant::now(),
                running: false,
                tracking: false,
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
            update_title(hwnd);
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
            // Lance l'animation d'ouverture.
            with(|a| a.wake(hwnd));
            if updates && auto {
                ask_updater(hwnd, Ask::Check);
            }

            let mut m: MSG = zeroed();
            while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }

    /// Notes des versions installées depuis la dernière lecture. Elles sont marquées comme lues tout de suite :
    /// elles ne reviennent jamais, même si Calco est coupé brutalement.
    fn unread_notes() -> Vec<notes::Release> {
        let current = number(CURRENT).unwrap_or(0);
        let seen = reg_get("NotesVues", 0);
        if seen >= current {
            return Vec::new();
        }
        // Ces valeurs existent dès que Calco a servi une fois avec Internet, ou qu'un réglage a changé.
        let known = ["Verification", "Theme", "Disponible"].into_iter().any(|n| reg_get(n, u32::MAX) != u32::MAX);
        reg_set("NotesVues", current);
        notes::unread(notes::read(notes::SOURCE), seen, current, known)
    }

    /// Le titre suit la fenêtre des nouveautés, pour les lecteurs d'écran.
    unsafe fn update_title(hwnd: HWND) {
        let open = with(|a| a.ui.notes_open()).unwrap_or(false);
        let t = if open { format!("Calco {CURRENT} : quoi de neuf") } else { "Calco".into() };
        unsafe { SetWindowTextW(hwnd, wide(&t).as_ptr()) };
    }

    fn updater() -> Option<PathBuf> {
        let p = std::env::current_exe().ok()?.with_file_name("Calco-maj.exe");
        p.is_file().then_some(p)
    }

    /// Existe seulement le temps d'une mise à jour.
    fn history_file() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Calco").join("historique.txt"))
    }
    fn save_history(ui: &Ui) {
        let text = ui.export_history();
        if let Some(f) = history_file().filter(|_| !text.is_empty()) {
            let _ = f.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(f, text);
        }
    }

    fn reg_read(key: &str, name: &str, default: u32) -> u32 {
        let (mut v, mut n) = (0u32, 4u32);
        let r = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(),
                RRF_RT_REG_DWORD, null_mut(), (&raw mut v).cast(), &mut n,
            )
        };
        if r == 0 { v } else { default }
    }
    fn reg_get(name: &str, default: u32) -> u32 {
        reg_read("Software\\Calco", name, default)
    }
    fn reg_set(name: &str, v: u32) {
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER, wide("Software\\Calco").as_ptr(), wide(name).as_ptr(),
                REG_DWORD, (&raw const v).cast(), 4,
            );
        }
    }

    fn reg_text(name: &str) -> Option<String> {
        let (mut buf, mut n) = ([0u16; 1024], 2048u32);
        let r = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER, wide("Software\\Calco").as_ptr(), wide(name).as_ptr(),
                RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr().cast(), &mut n,
            )
        };
        (r == 0).then(|| String::from_utf16_lossy(&buf[..(n as usize / 2).saturating_sub(1)]))
    }
    fn reg_set_text(name: &str, v: &str) {
        let v = wide(v);
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER, wide("Software\\Calco").as_ptr(), wide(name).as_ptr(),
                REG_SZ, v.as_ptr().cast(), v.len() as u32 * 2,
            );
        }
    }

    fn read_prefs() -> Prefs {
        let d = Prefs::default();
        Prefs {
            theme: reg_get("Theme", d.theme as u32) as usize,
            follow: reg_get("SuivreWindows", d.follow as u32) != 0,
            dark: reg_get("Sombre", d.dark as u32) as usize,
            light: reg_get("Clair", d.light as u32) as usize,
            animations: reg_get("Animations", d.animations as u32) != 0,
            auto: reg_get("Auto", d.auto as u32) != 0,
            science: reg_get("Fonctions", d.science as u32) != 0,
            rad: reg_get("Radians", d.rad as u32) != 0,
            convert: reg_get("Conversion", d.convert),
            // Le registre de Windows fait foi : un autre programme peut avoir repris la touche.
            calc_key: std::env::current_exe().is_ok_and(|e| touche::is_on(&e)),
        }
    }
    fn save_prefs(p: Prefs) {
        for (name, v) in [
            ("Theme", p.theme as u32),
            ("SuivreWindows", p.follow as u32),
            ("Sombre", p.dark as u32),
            ("Clair", p.light as u32),
            ("Animations", p.animations as u32),
            ("Auto", p.auto as u32),
            ("Fonctions", p.science as u32),
            ("Radians", p.rad as u32),
            ("Conversion", p.convert),
        ] {
            reg_set(name, v);
        }
    }

    fn windows_is_light() -> bool {
        reg_read("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "AppsUseLightTheme", 1) != 0
    }
    fn windows_animates() -> bool {
        let mut on: i32 = 1;
        unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
        on != 0
    }

    fn now() -> u32 {
        SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs() as u32)
    }
    /// « 24/12/2026 à 19:10 », à l'heure du PC. Vide si la date est inconnue.
    fn local_date(t: u32) -> String {
        if t == 0 {
            return String::new();
        }
        let ticks = (t as u64 + 11_644_473_600) * 10_000_000;
        let ft = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
        unsafe {
            let (mut utc, mut l): (SYSTEMTIME, SYSTEMTIME) = (zeroed(), zeroed());
            FileTimeToSystemTime(&ft, &mut utc);
            if SystemTimeToTzSpecificLocalTime(null(), &utc, &mut l) == 0 {
                l = utc;
            }
            format!("{:02}/{:02}/{} à {:02}:{:02}", l.wDay, l.wMonth, l.wYear, l.wHour, l.wMinute)
        }
    }

    /// Ce que dit Calco-maj.exe.
    enum News {
        Percent(u8),
        /// Fin d'une recherche : code de sortie et nouveautés.
        Checked(u32, Vec<String>),
        /// Fin d'un téléchargement. L'installateur est lancé si le code vaut 0.
        Installed(u32),
        /// Taux de change lus, ou code d'échec.
        Rates(Result<String, u32>),
    }
    #[derive(Clone, Copy, PartialEq)]
    enum Ask {
        Check,
        Install,
        Rates,
    }
    /// Les taux changent une fois par jour : ils sont relus au plus toutes les six heures.
    const RATES_AGE: u32 = 6 * 3600;
    static NEWS: Mutex<Vec<News>> = Mutex::new(Vec::new());

    /// Lance Calco-maj.exe et attend sa réponse dans un fil qui se ferme ensuite.
    fn ask_updater(hwnd: HWND, ask: Ask) {
        let window = hwnd as usize;
        let tell = move |n: News| {
            if let Ok(mut q) = NEWS.lock() {
                q.push(n);
            }
            unsafe { PostMessageW(window as HWND, WM_NEWS, 0, 0) };
        };
        std::thread::spawn(move || {
            let (mut notes, mut rates) = (Vec::new(), None);
            let word = match ask {
                Ask::Check => "verifier",
                Ask::Install => "installer",
                Ask::Rates => "taux",
            };
            let code = run_updater(word, |line| {
                if let Some(n) = line.strip_prefix("P ").and_then(|n| n.parse().ok()) {
                    tell(News::Percent(n));
                } else if let Some(n) = line.strip_prefix("note=") {
                    notes.push(n.to_string());
                } else if let Some(t) = line.strip_prefix("taux=") {
                    rates = Some(t.to_string());
                }
            });
            let code = code.unwrap_or(FAILED);
            tell(match ask {
                Ask::Check => News::Checked(code, notes),
                Ask::Install => News::Installed(code),
                Ask::Rates => News::Rates(rates.ok_or(code)),
            });
        });
    }
    fn run_updater(word: &str, mut line: impl FnMut(&str)) -> Option<u32> {
        const NO_CONSOLE: u32 = 0x0800_0000;
        let mut c = Command::new(updater()?)
            .arg(word)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(NO_CONSOLE)
            .spawn()
            .ok()?;
        for l in BufReader::with_capacity(1024, c.stdout.take()?).lines().map_while(Result::ok) {
            line(&l);
        }
        c.wait().ok()?.code().map(|c| c as u32)
    }

    unsafe fn read_news(a: &mut App, hwnd: HWND) {
        let all = NEWS.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
        for n in all {
            match n {
                News::Rates(Ok(t)) => match Rates::read(&t) {
                    Some(r) => {
                        reg_set_text("Taux", &t);
                        reg_set("TauxLe", now());
                        a.ui.set_rates(r);
                    }
                    None => a.ui.set_net(Net::Offline),
                },
                News::Rates(Err(_)) => a.ui.set_net(Net::Offline),
                News::Percent(n) => a.ui.set_phase(Phase::Downloading(n)),
                // L'installateur ferme Calco. S'il n'y arrive pas, le bouton revient.
                News::Installed(UP_TO_DATE) => {
                    a.ui.set_phase(Phase::Installing);
                    unsafe { SetTimer(hwnd, TIMEOUT, 60_000, None) };
                }
                News::Installed(_) => a.ui.set_phase(Phase::Failed),
                // Un téléchargement est en cours : son état compte plus.
                News::Checked(..) if matches!(a.ui.phase(), Phase::Downloading(_) | Phase::Installing) => {}
                News::Checked(OFFLINE, _) => a.ui.set_phase(Phase::Offline),
                News::Checked(code, notes) if code == UP_TO_DATE || code > 1000 => {
                    let t = now();
                    reg_set("Verification", t);
                    reg_set("Disponible", code);
                    a.ui.set_checked(local_date(t));
                    if is_newer(code) {
                        let notes: Vec<&str> = notes.iter().map(String::as_str).collect();
                        a.ui.set_news(&label(code), &notes, &a.fonts);
                    } else {
                        a.ui.forget_news();
                        a.ui.set_phase(Phase::UpToDate);
                    }
                }
                News::Checked(..) => a.ui.set_phase(Phase::Unreachable),
            }
        }
        unsafe { a.wake(hwnd) };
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
                    if let Some(Ok(t)) = with(|a| a.ui.clipboard_text()) {
                        set_clipboard(hwnd, &t);
                    }
                }
                Effect::Save => {
                    if let Some(p) = with(|a| a.ui.prefs()) {
                        save_prefs(p);
                    }
                }
                Effect::Rates => {
                    if let Some(p) = with(|a| a.ui.prefs()) {
                        save_prefs(p);
                    }
                    let old = now().saturating_sub(reg_get("TauxLe", 0)) > RATES_AGE;
                    if old && updater().is_some() {
                        with(|a| {
                            a.ui.set_net(Net::Loading);
                            a.wake(hwnd);
                        });
                        ask_updater(hwnd, Ask::Rates);
                    }
                }
                Effect::CalcKey(on) => {
                    if let Ok(e) = std::env::current_exe() {
                        touche::set(&e, on);
                    }
                }
                Effect::Check => ask_updater(hwnd, Ask::Check),
                Effect::Update => ask_updater(hwnd, Ask::Install),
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
            let r = with(|a| {
                let before = a.ui.notes_open();
                let e = f(&mut a.ui);
                a.wake(hwnd);
                (e, before != a.ui.notes_open())
            });
            let Some((e, closed)) = r else { return };
            if closed {
                update_title(hwnd);
            }
            apply(hwnd, e);
        }
    }

    /// Un autre programme peut tenir le presse papiers un court instant.
    unsafe fn open_clipboard(hwnd: HWND) -> bool {
        (0..10).any(|i| {
            if i > 0 {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            unsafe { OpenClipboard(hwnd) != 0 }
        })
    }

    unsafe fn set_clipboard(hwnd: HWND, t: &str) {
        unsafe {
            if !open_clipboard(hwnd) {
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
            if !open_clipboard(hwnd) {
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

    /// Fait défiler ce qui est ouvert, en crans de molette.
    unsafe fn scroll(hwnd: HWND, notches: f32) {
        with(|a| {
            if a.ui.wheel(notches) {
                unsafe { a.wake(hwnd) };
            }
        });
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
                WM_TIMER if wp == TIMEOUT => {
                    KillTimer(hwnd, TIMEOUT);
                    with(|a| {
                        a.ui.set_phase(Phase::Failed);
                        a.wake(hwnd);
                    });
                }
                WM_NEWS => {
                    with(|a| read_news(a, hwnd));
                }
                WM_SAVE_AND_CLOSE => {
                    with(|a| save_history(&a.ui));
                    DestroyWindow(hwnd);
                }
                WM_SETTINGCHANGE => {
                    with(|a| {
                        a.ui.set_system_motion(windows_animates());
                        a.ui.set_system_light(windows_is_light());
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
                WM_SETCURSOR if lp as u32 & 0xffff == HTCLIENT && with(|a| a.ui.over_text()) == Some(true) => {
                    SetCursor(LoadCursorW(null_mut(), IDC_IBEAM));
                    return 1;
                }
                WM_MOUSELEAVE => {
                    with(|a| {
                        a.tracking = false;
                        if a.ui.pointer_leave() {
                            a.wake(hwnd);
                        }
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
                    scroll(hwnd, ((wp >> 16) as i16) as f32 / 120.0);
                }
                WM_CHAR => {
                    let c = char::from_u32(wp as u32).unwrap_or('\0');
                    match c {
                        '\r' | '\n' | '=' => act(hwnd, |u| u.act(Act::Equals)),
                        '\u{8}' => act(hwnd, |u| u.act(Act::Back)),
                        '\u{1b}' => act(hwnd, |u| u.escape()),
                        '\u{3}' => act(hwnd, |u| u.copy()),
                        '\u{16}' => {
                            let t = get_clipboard(hwnd);
                            act(hwnd, |u| {
                                u.paste(&t);
                                Effect::None
                            });
                        }
                        '\u{1a}' => act(hwnd, |u| u.act(Act::Undo)),
                        '\u{19}' => act(hwnd, |u| u.act(Act::Redo)),
                        'c' | 'C' => act(hwnd, |u| u.act(Act::Convert)),
                        'f' | 'F' => act(hwnd, |u| u.act(Act::Science)),
                        't' | 'T' => act(hwnd, |u| u.act(Act::Themes)),
                        's' | 'S' => act(hwnd, |u| u.act(Act::Settings)),
                        'h' | 'H' => act(hwnd, |u| u.act(Act::History)),
                        c => {
                            if let Some(k) = map_char(c) {
                                act(hwnd, |u| u.act(Act::Ch(k)));
                            }
                        }
                    }
                }
                WM_KEYDOWN => match wp as u16 {
                    VK_DELETE => act(hwnd, |u| u.act(Act::Delete)),
                    VK_F1 => act(hwnd, |u| u.act(Act::Help)),
                    VK_LEFT => act(hwnd, |u| u.act(Act::Left)),
                    VK_RIGHT => act(hwnd, |u| u.act(Act::Right)),
                    VK_F9 => act(hwnd, |u| u.act(Act::Sign)),
                    VK_UP => scroll(hwnd, 1.0),
                    VK_DOWN => scroll(hwnd, -1.0),
                    VK_PRIOR => scroll(hwnd, 5.0),
                    VK_NEXT => scroll(hwnd, -5.0),
                    k @ (VK_HOME | VK_END) => {
                        let up = k == VK_HOME;
                        if with(|a| a.ui.has_list()) == Some(true) {
                            scroll(hwnd, if up { 9999.0 } else { -9999.0 });
                        } else {
                            act(hwnd, |u| u.act(if up { Act::Begin } else { Act::End }));
                        }
                    }
                    _ => {}
                },
                WM_SIZE => {
                    with(|a| {
                        if wp == SIZE_MINIMIZED as usize {
                            a.sleep(hwnd);
                        } else {
                            a.ui.mark_all();
                            a.wake(hwnd);
                        }
                    });
                }
                WM_DPICHANGED => {
                    let r = &*(lp as *const RECT);
                    let mut mi: MONITORINFO = zeroed();
                    mi.cbSize = size_of::<MONITORINFO>() as u32;
                    GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mi);
                    SetWindowPos(hwnd, null_mut(), r.left, r.top, 0, 0, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOSIZE);
                    with(|a| {
                        a.scale = fit_scale((wp & 0xffff) as f32 / 96.0, mi.rcWork);
                        a.ui.mark_all();
                        a.render(hwnd);
                        a.wake(hwnd);
                    });
                }
                WM_DESTROY => PostQuitMessage(0),
                _ => return DefWindowProcW(hwnd, msg, wp, lp),
            }
            0
        }
    }
}
