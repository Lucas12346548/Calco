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
    use calco_core::ui::{Act, Effect, H, LOW, Net, Phase, Prefs, SIZES, Step, Ui, W, scale_for};
    use calco_core::units::Rates;
    use calco_core::{notes, touche, veille};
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
    use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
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
    /// Lignes dessinées à la fois en plein écran.
    const BAND: i32 = 64;
    const HISTORY_MAX: usize = 50;
    /// Ctrl enfoncé pendant un tour de molette.
    const CTRL_HELD: u32 = 8;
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
        /// Taille de la fenêtre en pixels.
        w: i32,
        h: i32,
        /// En plein écran : fenêtre ordinaire, sans transparence, dessinée par bandes.
        full: bool,
    }

    impl App {
        /// La fenêtre a pris cette taille : tout se replace. `base` est l'échelle de Windows.
        fn fit(&mut self, w: i32, h: i32, base: f32, full: bool) {
            (self.w, self.h, self.full) = (w, h, full);
            self.scale = scale_for(w as f32, h as f32, base);
            self.ui.set_view(w as f32 / self.scale, h as f32 / self.scale, full);
            self.ui.set_size(((w as f32 / W).min(h as f32 / H) / base * 100.0).round() as u32);
        }

        /// Une fenêtre en plein écran prend trop de mémoire en une seule image : elle se dessine par bandes,
        /// et Windows garde le résultat.
        unsafe fn render_full(&mut self, hwnd: HWND) {
            unsafe {
                if self.surface.as_ref().is_none_or(|s| (s.w, s.h) != (self.w, BAND)) {
                    self.surface = None;
                    self.surface = Surface::new(self.w, BAND);
                }
                let Some(s) = &self.surface else { return };
                let to = GetDC(hwnd);
                let buf = std::slice::from_raw_parts_mut(s.bits, (self.w * BAND) as usize);
                self.ui.draw_bands(buf, self.w, self.h, BAND, self.scale, &self.fonts, |_, [x0, y0, x1, y1], first| {
                    BitBlt(to, x0, y0, x1 - x0, y1 - y0, s.dc, x0, y0 - first, SRCCOPY);
                    // La copie doit finir avant que la bande suivante prenne la place.
                    GdiFlush();
                });
                ReleaseDC(hwnd, to);
            }
        }

        /// Redessine les zones qui ont changé et n'envoie qu'elles à Windows.
        unsafe fn render(&mut self, hwnd: HWND) {
            unsafe {
                if !self.ui.is_dirty() {
                    return;
                }
                if self.full {
                    return self.render_full(hwnd);
                }
                let (w, h) = (self.w, self.h);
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
            if std::env::args().any(|a| a == veille::WORD) {
                return veille::run();
            }
            let inst = GetModuleHandleW(null());
            let class = wide("CalcoWindow");
            // Touche Calculatrice du clavier : un Calco déjà ouvert passe devant.
            let touched = std::env::args().any(|a| a == touche::WORD);
            if touched {
                let open = FindWindowW(class.as_ptr(), null());
                if !open.is_null() {
                    if IsIconic(open) != 0 {
                        ShowWindow(open, SW_RESTORE);
                    }
                    come_first(open);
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
            // Une deuxième fenêtre s'ouvre un peu plus loin, pour ne pas cacher la première.
            let shift = if FindWindowW(class.as_ptr(), null()).is_null() { 0 } else { 32 };
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_APPWINDOW,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_THICKFRAME,
                CW_USEDEFAULT, 0, 0, 0,
                null_mut(), null_mut(), inst, null(),
            );
            if hwnd.is_null() {
                return;
            }
            // Même place que la dernière fois, si un écran s'y trouve encore.
            let place = saved_place().map(|(x, y)| (x + shift, y + shift));
            let shape = saved_shape();
            let place = place.filter(|&(x, y)| {
                let (w, h) = shape.unwrap_or((W, H));
                let r = RECT { left: x, top: y, right: x + w as i32, bottom: y + h as i32 };
                !MonitorFromRect(&r, MONITOR_DEFAULTTONULL).is_null()
            });
            if let Some((x, y)) = place {
                SetWindowPos(hwnd, null_mut(), x, y, 0, 0, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOSIZE);
            }
            let dpi = GetDpiForWindow(hwnd).max(96);
            let small = GetSystemMetricsForDpi(SM_CXSMICON, dpi);
            let hsmall = LoadImageW(inst, icon, IMAGE_ICON, small, small, LR_SHARED);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, hsmall as isize);

            let fonts = Fonts::load();
            let mut ui = Ui::new();
            ui.set_system_motion(windows_animates());
            ui.set_prefs(read_prefs(), windows_is_light());
            if let Some(t) = history_file().and_then(|f| std::fs::read_to_string(f).ok()) {
                ui.import_history(&t);
            }
            if !ui.prefs().keep {
                forget_history();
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
            // La veille a pu être fermée depuis l'ouverture de la session.
            if ui.prefs().replace {
                if let Ok(e) = std::env::current_exe() {
                    veille::start(&e);
                }
            }
            ui.show_notes(&unread_notes());
            let mut app = App {
                ui,
                fonts,
                surface: None,
                scale: 1.0,
                last: Instant::now(),
                running: false,
                tracking: false,
                w: 0,
                h: 0,
                full: false,
            };

            // Sinon, le centre de l'écran. Calco ne le dépasse jamais.
            let r = work_area(hwnd);
            let base = dpi as f32 / 96.0;
            // Avant la 1.6.0, seule une taille en pour cent était gardée.
            let k = app.ui.prefs().size as f32 / 100.0;
            let (w, h) = shape.unwrap_or((W * k, H * k));
            let (w, h) = fit_screen((w * base).round(), (h * base).round(), r);
            app.fit(w, h, base, false);
            let (x, y) = place.unwrap_or(((r.left + r.right - w) / 2, (r.top + r.bottom - h) / 2));
            let (x, y) = keep_inside(x, y, w, h, r);
            SetWindowPos(hwnd, null_mut(), x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
            app.render(hwnd);
            APP.with(|a| *a.borrow_mut() = Some(app));
            update_title(hwnd);
            ShowWindow(hwnd, if reg_get("Plein", 0) == 1 && shift == 0 { SW_SHOWMAXIMIZED } else { SW_SHOW });
            if touched { come_first(hwnd) } else { _ = SetForegroundWindow(hwnd) }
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

    /// Passe devant. Windows le refuse à un programme que la personne n'a pas ouvert elle même, comme ici quand Calco
    /// remplace une calculatrice qu'elle vient de demander : Calco se joint alors un instant à la fenêtre de devant.
    unsafe fn come_first(hwnd: HWND) {
        unsafe {
            for _ in 0..20 {
                if SetForegroundWindow(hwnd) != 0 && GetForegroundWindow() == hwnd {
                    return;
                }
                let (me, other) = (GetCurrentThreadId(), GetWindowThreadProcessId(GetForegroundWindow(), null_mut()));
                if other != 0 && other != me && AttachThreadInput(me, other, 1) != 0 {
                    BringWindowToTop(hwnd);
                    SetForegroundWindow(hwnd);
                    AttachThreadInput(me, other, 0);
                }
                if GetForegroundWindow() == hwnd {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(15));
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

    /// Les 50 derniers calculs. Sans « Garder l'historique », il existe seulement le temps d'une mise à jour.
    fn history_file() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Calco").join("historique.txt"))
    }
    /// Le fichier est remplacé d'un coup : une coupure laisse l'ancien ou le nouveau, jamais une moitié.
    fn write_history(text: &str) {
        if let Some(f) = history_file().filter(|_| !text.is_empty()) {
            let new = f.with_extension("nouveau");
            let _ = f.parent().map(std::fs::create_dir_all);
            if std::fs::write(&new, text).is_err() || std::fs::rename(&new, f).is_err() {
                let _ = std::fs::remove_file(new);
            }
        }
    }
    /// Ajoute un calcul en tête. Deux fenêtres ouvertes gardent ainsi chacune les leurs.
    fn record(line: &str) {
        let old = history_file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
        let text = std::iter::once(line).chain(old.split_inclusive('\n').take(HISTORY_MAX - 1)).collect::<String>();
        write_history(&text);
    }
    fn forget_history() {
        if let Some(f) = history_file() {
            let _ = std::fs::remove_file(f);
        }
    }

    /// Dernière place de la fenêtre. Les nombres négatifs existent : un écran peut être à gauche du premier.
    fn saved_place() -> Option<(i32, i32)> {
        const NONE: u32 = i32::MIN as u32;
        let (x, y) = (reg_get("X", NONE), reg_get("Y", NONE));
        (x != NONE && y != NONE).then_some((x as i32, y as i32)).filter(|(x, y)| x.abs() < 100_000 && y.abs() < 100_000)
    }
    /// Dernière forme, sans l'échelle de Windows : elle reste bonne sur un autre écran.
    fn saved_shape() -> Option<(f32, f32)> {
        let (w, h) = (reg_get("Largeur", 0) as f32 / 100.0, reg_get("Hauteur", 0) as f32 / 100.0);
        ((60.0..40_000.0).contains(&w) && (60.0..40_000.0).contains(&h)).then_some((w, h))
    }
    /// Garde la place et la forme de la fenêtre ordinaire, même pendant qu'elle est en plein écran ou réduite.
    unsafe fn save_place(hwnd: HWND) {
        unsafe {
            let mut p: WINDOWPLACEMENT = zeroed();
            p.length = size_of::<WINDOWPLACEMENT>() as u32;
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            if GetWindowPlacement(hwnd, &mut p) == 0 || GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mi) == 0 {
                return;
            }
            // Windows compte cette place depuis le coin libre de l'écran, sans la barre des tâches.
            let (dx, dy) = (mi.rcWork.left - mi.rcMonitor.left, mi.rcWork.top - mi.rcMonitor.top);
            let (r, base) = (p.rcNormalPosition, base(hwnd));
            let hundredths = |n: i32| (n as f32 / base * 100.0).round() as u32;
            let full = IsZoomed(hwnd) != 0 || IsIconic(hwnd) != 0 && p.flags & WPF_RESTORETOMAXIMIZED != 0;
            for (name, v) in [
                ("X", (r.left + dx) as u32),
                ("Y", (r.top + dy) as u32),
                ("Largeur", hundredths(r.right - r.left)),
                ("Hauteur", hundredths(r.bottom - r.top)),
                ("Plein", full as u32),
            ] {
                reg_set(name, v);
            }
        }
    }
    /// Pixels par unité, selon l'échelle de Windows.
    unsafe fn base(hwnd: HWND) -> f32 {
        unsafe { GetDpiForWindow(hwnd).max(96) as f32 / 96.0 }
    }
    unsafe fn work_area(hwnd: HWND) -> RECT {
        unsafe {
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mi);
            mi.rcWork
        }
    }
    fn keep_inside(x: i32, y: i32, w: i32, h: i32, r: RECT) -> (i32, i32) {
        (x.min(r.right - w).max(r.left), y.min(r.bottom - h).max(r.top))
    }
    /// Réduit une taille trop grande pour l'écran, sans changer sa forme.
    fn fit_screen(w: f32, h: f32, work: RECT) -> (i32, i32) {
        let k = ((work.right - work.left) as f32 / w).min((work.bottom - work.top) as f32 / h);
        let k = if k > 0.1 { k.min(1.0) } else { 1.0 };
        ((w * k).round() as i32, (h * k).round() as i32)
    }

    /// Applique la taille des réglages. Le point sous la souris ne bouge pas : un bouton reste sous le doigt.
    /// `shape` rend aussi la forme de base.
    unsafe fn resize(hwnd: HWND, shape: bool) {
        unsafe {
            let (base, work) = (base(hwnd), work_area(hwnd));
            let (mut r, mut m): (RECT, POINT) = (zeroed(), zeroed());
            GetWindowRect(hwnd, &mut r);
            GetCursorPos(&mut m);
            let Some(size) = with(|a| a.ui.prefs().size as f32 / 100.0 * base) else { return };
            let (w0, h0) = ((r.right - r.left).max(1) as f32, (r.bottom - r.top).max(1) as f32);
            let k = size / (w0 / W).min(h0 / H);
            let (w, h) = if shape { (W * size, H * size) } else { (w0 * k, h0 * k) };
            let (w, h) = fit_screen(w, h, work);
            let over = m.x >= r.left && m.x < r.right && m.y >= r.top && m.y < r.bottom;
            let (cx, cy) = if over { (m.x, m.y) } else { ((r.left + r.right) / 2, (r.top + r.bottom) / 2) };
            let at = |c: i32, a: i32, k: f32| c - ((c - a) as f32 * k).round() as i32;
            let (x, y) = keep_inside(at(cx, r.left, w as f32 / w0), at(cy, r.top, h as f32 / h0), w, h, work);
            SetWindowPos(hwnd, null_mut(), x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
            // L'écran n'a pas plus de place : le réglage montre la vraie taille.
            refit(hwnd);
            save_place(hwnd);
        }
    }

    /// Adapte Calco à la taille actuelle de la fenêtre et le redessine tout de suite.
    unsafe fn refit(hwnd: HWND) {
        unsafe {
            if IsIconic(hwnd) != 0 {
                return;
            }
            let (mut r, full, base): (RECT, _, _) = (zeroed(), IsZoomed(hwnd) != 0, base(hwnd));
            // Le plein écran s'arrête à la barre des tâches, sur n'importe quel écran.
            if full {
                let (want, _) = full_area(hwnd);
                GetWindowRect(hwnd, &mut r);
                if (r.left, r.top, r.right, r.bottom) != (want.left, want.top, want.right, want.bottom) {
                    SetWindowPos(hwnd, null_mut(), want.left, want.top, want.right - want.left, want.bottom - want.top, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOSENDCHANGING);
                }
            }
            // La transparence sert aux coins ronds. En plein écran, elle coûterait une image entière.
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let layered = WS_EX_LAYERED as isize;
            if (style & layered == 0) != full {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style ^ layered);
                with(|a| a.surface = None);
            }
            GetWindowRect(hwnd, &mut r);
            with(|a| {
                a.fit((r.right - r.left).max(1), (r.bottom - r.top).max(1), base, full);
                a.render(hwnd);
                a.wake(hwnd);
            });
        }
    }

    /// Place du plein écran, et la même comptée depuis le coin de l'écran.
    unsafe fn full_area(hwnd: HWND) -> (RECT, POINT) {
        unsafe {
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mi);
            let (mut r, m) = (mi.rcWork, mi.rcMonitor);
            // Barre des tâches masquée : une ligne reste libre, sinon elle ne pourrait plus revenir.
            if (r.left, r.top, r.right, r.bottom) == (m.left, m.top, m.right, m.bottom) {
                r.bottom -= 1;
            }
            (r, POINT { x: r.left - m.left, y: r.top - m.top })
        }
    }

    /// Bord ou coin sous la souris, pour changer la taille.
    unsafe fn border(hwnd: HWND, lp: LPARAM) -> Option<u32> {
        let mut r: RECT = unsafe { zeroed() };
        unsafe { GetWindowRect(hwnd, &mut r) };
        let (x, y) = ((lp as i16) as i32, ((lp >> 16) as i16) as i32);
        let s = with(|a| (!a.full).then_some(a.scale))??;
        let near = |d: i32, m: f32| d >= 0 && (d as f32) < (m * s).max(m);
        let (l, t, rr, b) = (x - r.left, y - r.top, r.right - 1 - x, r.bottom - 1 - y);
        // Les coins sont arrondis : leur pointe est vide et ne reçoit pas la souris. En haut, les boutons gardent leur place.
        let corner = |a: i32, b: i32| near(a, 14.0) && near(b, 14.0) && (near(a, 6.0) || near(b, 6.0));
        Some(match () {
            _ if near(l, 14.0) && near(b, 14.0) => HTBOTTOMLEFT,
            _ if near(rr, 14.0) && near(b, 14.0) => HTBOTTOMRIGHT,
            _ if corner(l, t) => HTTOPLEFT,
            _ if corner(rr, t) => HTTOPRIGHT,
            _ if near(l, 5.0) => HTLEFT,
            _ if near(rr, 5.0) => HTRIGHT,
            _ if near(b, 5.0) => HTBOTTOM,
            _ if near(t, 4.0) => HTTOP,
            _ => return None,
        })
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
            keep: reg_get("Garder", d.keep as u32) != 0,
            size: reg_get("Taille", d.size),
            calc_key: std::env::current_exe().is_ok_and(|e| touche::is_on(&e)),
            replace: std::env::current_exe().is_ok_and(|e| veille::is_on(&e)),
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
            ("Garder", p.keep as u32),
            ("Taille", p.size),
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
                    let Some((p, all)) = with(|a| (a.ui.prefs(), a.ui.export_history())) else { return };
                    save_prefs(p);
                    if !p.keep {
                        forget_history();
                    } else if history_file().is_some_and(|f| !f.exists()) {
                        write_history(&all);
                    }
                }
                Effect::Record => {
                    if let Some(Some(l)) = with(|a| a.ui.last_record().filter(|_| a.ui.prefs().keep)) {
                        record(&l);
                    }
                }
                Effect::Forget => forget_history(),
                Effect::Resize => resize(hwnd, false),
                Effect::Reshape => resize(hwnd, true),
                Effect::Maximize => {
                    ShowWindow(hwnd, if IsZoomed(hwnd) != 0 { SW_RESTORE } else { SW_MAXIMIZE });
                    save_place(hwnd);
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
                Effect::Replace(on) => {
                    if let Ok(e) = std::env::current_exe() {
                        veille::set(&e, on);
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

    fn down(key: u16) -> bool {
        unsafe { GetKeyState(key as i32) < 0 }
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
                    // Avec « Garder l'historique », le fichier est déjà à jour.
                    if let Some(Some(t)) = with(|a| (!a.ui.prefs().keep).then(|| a.ui.export_history())) {
                        write_history(&t);
                    }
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
                    let notches = ((wp >> 16) as i16) as f32 / 120.0;
                    if wp as u32 & CTRL_HELD != 0 {
                        act(hwnd, |u| u.act(if notches > 0.0 { Act::Larger } else { Act::Smaller }));
                    } else {
                        scroll(hwnd, notches);
                    }
                }
                WM_NCHITTEST => {
                    if let Some(edge) = border(hwnd, lp) {
                        return edge as LRESULT;
                    }
                    // Le haut de la fenêtre la déplace. Windows gère alors le double clic et le collage sur un bord.
                    let mut m = POINT { x: (lp as i16) as i32, y: ((lp >> 16) as i16) as i32 };
                    ScreenToClient(hwnd, &mut m);
                    let bar = with(|a| a.ui.is_drag_zone(m.x as f32 / a.scale, m.y as f32 / a.scale));
                    return if bar == Some(true) { HTCAPTION } else { HTCLIENT } as LRESULT;
                }
                // Calco dessine toute la fenêtre : Windows n'ajoute ni cadre ni fond.
                WM_NCCALCSIZE | WM_NCPAINT => {}
                WM_ERASEBKGND => return 1,
                WM_NCACTIVATE => return DefWindowProcW(hwnd, msg, wp, -1),
                WM_PAINT if with(|a| a.full) == Some(true) => {
                    let mut p: PAINTSTRUCT = zeroed();
                    BeginPaint(hwnd, &mut p);
                    EndPaint(hwnd, &p);
                    with(|a| {
                        a.ui.mark_all();
                        a.render(hwnd);
                        a.wake(hwnd);
                    });
                }
                WM_GETMINMAXINFO => {
                    let (r, at) = full_area(hwnd);
                    let k = base(hwnd) * SIZES.0 as f32 / 100.0;
                    let i = &mut *(lp as *mut MINMAXINFO);
                    i.ptMaxPosition = at;
                    i.ptMaxSize = POINT { x: r.right - r.left, y: r.bottom - r.top };
                    i.ptMinTrackSize = POINT { x: (W * k).round() as i32, y: (LOW * k).round() as i32 };
                }
                WM_EXITSIZEMOVE => save_place(hwnd),
                WM_CHAR => {
                    let c = char::from_u32(wp as u32).unwrap_or('\0');
                    // Ctrl + 0 n'écrit pas un zéro. AltGr compte comme Ctrl + Alt et écrit normalement.
                    if c >= ' ' && down(VK_CONTROL) && !down(VK_MENU) {
                        return 0;
                    }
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
                        '\u{1}' => act(hwnd, |u| u.act(Act::SelectAll)),
                        // Couper : copier, puis effacer.
                        '\u{18}' if with(|a| a.ui.ed.selection().is_some()) == Some(true) => {
                            act(hwnd, |u| u.copy());
                            act(hwnd, |u| u.act(Act::Cut));
                        }
                        '\u{1a}' => act(hwnd, |u| u.act(Act::Undo)),
                        '\u{19}' => act(hwnd, |u| u.act(Act::Redo)),
                        'c' | 'C' => act(hwnd, |u| u.act(Act::Convert)),
                        'f' | 'F' => act(hwnd, |u| u.act(Act::Science)),
                        't' | 'T' => act(hwnd, |u| u.act(Act::Themes)),
                        's' | 'S' => act(hwnd, |u| u.act(Act::Settings)),
                        c => {
                            if let Some(Some(a)) = with(|a| a.ui.letter(c)) {
                                act(hwnd, |u| u.act(a));
                            } else if let Some(k) = map_char(c) {
                                act(hwnd, |u| u.act(Act::Ch(k)));
                            }
                        }
                    }
                }
                WM_KEYDOWN => match wp as u16 {
                    VK_ADD | VK_OEM_PLUS if down(VK_CONTROL) => act(hwnd, |u| u.act(Act::Larger)),
                    VK_SUBTRACT | VK_OEM_MINUS if down(VK_CONTROL) => act(hwnd, |u| u.act(Act::Smaller)),
                    VK_0 | VK_NUMPAD0 if down(VK_CONTROL) => act(hwnd, |u| u.act(Act::NormalSize)),
                    VK_DELETE => act(hwnd, |u| u.act(Act::Delete)),
                    VK_F1 => act(hwnd, |u| u.act(Act::Help)),
                    VK_F11 => act(hwnd, |u| u.act(Act::Maximize)),
                    k @ (VK_LEFT | VK_RIGHT | VK_HOME | VK_END) if down(VK_SHIFT) => act(hwnd, |u| {
                        u.act(Act::Select(match k {
                            VK_LEFT => Step::Left,
                            VK_RIGHT => Step::Right,
                            VK_HOME => Step::Begin,
                            _ => Step::End,
                        }))
                    }),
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
                WM_SIZE if wp == SIZE_MINIMIZED as usize => {
                    with(|a| a.sleep(hwnd));
                }
                WM_SIZE => refit(hwnd),
                // L'écran a changé de définition : Calco reste dedans.
                WM_DISPLAYCHANGE if IsZoomed(hwnd) == 0 && IsIconic(hwnd) == 0 => {
                    let (mut r, work): (RECT, _) = (zeroed(), work_area(hwnd));
                    GetWindowRect(hwnd, &mut r);
                    let (w, h) = fit_screen((r.right - r.left) as f32, (r.bottom - r.top) as f32, work);
                    let (x, y) = keep_inside(r.left, r.top, w, h, work);
                    SetWindowPos(hwnd, null_mut(), x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
                }
                WM_DPICHANGED => {
                    let r = &*(lp as *const RECT);
                    SetWindowPos(hwnd, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                    refit(hwnd);
                }
                WM_DESTROY => {
                    save_place(hwnd);
                    PostQuitMessage(0);
                }
                _ => return DefWindowProcW(hwnd, msg, wp, lp),
            }
            0
        }
    }
}
