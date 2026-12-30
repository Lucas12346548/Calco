//! Reconnaît les calculatrices de Windows. Relevé sur Windows 10, 11, Server 2022 et Server 2025 :
//! calc.exe, « calculator: », le menu Démarrer et la touche du clavier mènent tous à l'une de ces fenêtres.

/// `class` est la classe de la fenêtre, `exe` le chemin du programme.
pub fn known(class: &str, exe: &str) -> bool {
    let exe = exe.to_lowercase();
    let name = exe.rsplit('\\').next().unwrap_or("");
    // Celle de XP, puis celle de Vista, 7 et 8. La même est dans Windows 10 et 11 LTSC (win32calc.exe),
    // et dans les programmes qui la remettent sur Windows 10 et 11 (calc1.exe ou un autre nom).
    matches!(class, "SciCalc" | "CalcFrame")
        || matches!(name, "win32calc.exe" | "calc1.exe")
        // Celle du Store : Calculator.exe sur Windows 10, CalculatorApp.exe sur Windows 11.
        || exe.contains("\\microsoft.windowscalculator_")
}

#[cfg(test)]
mod tests {
    use super::known;

    #[test]
    fn toutes_les_calculatrices() {
        const STORE: &str = r"C:\Program Files\WindowsApps\Microsoft.WindowsCalculator_";
        for (class, exe) in [
            ("CalcFrame", r"C:\Windows\System32\win32calc.exe".to_string()),
            ("CalcFrame", r"C:\Windows\SysWOW64\WIN32CALC.EXE".into()),
            ("CalcFrame", r"C:\Windows\System32\calc1.exe".into()),
            ("CalcFrame", r"C:\Program Files\OldClassicCalc\calc1.exe".into()),
            ("CalcFrame", r"C:\Windows\System32\calc.exe".into()),
            ("CalcFrame", String::new()),
            ("SciCalc", r"D:\outils\calcxp.exe".into()),
            ("ApplicationFrameWindow", format!(r"{STORE}10.1906.55.0_x64__8wekyb3d8bbwe\Calculator.exe")),
            ("ApplicationFrameWindow", format!(r"{STORE}11.2607.0.0_x64__8wekyb3d8bbwe\CalculatorApp.exe")),
            ("ApplicationFrameWindow", format!(r"{STORE}11.2607.0.0_arm64__8wekyb3d8bbwe\CalculatorApp.exe")),
            ("WinUIDesktopWin32WindowClass", format!(r"{STORE}12.0.0.0_x64__8wekyb3d8bbwe\CalculatorApp.exe")),
        ] {
            assert!(known(class, &exe), "{class} {exe}");
        }
        // Rien d'autre n'est fermé, même une calculatrice d'une autre marque.
        for (class, exe) in [
            ("CalcoWindow", r"C:\Users\lucas\AppData\Local\Programs\Calco\Calco.exe"),
            ("ApplicationFrameWindow", r"C:\Windows\ImmersiveControlPanel\SystemSettings.exe"),
            ("ApplicationFrameWindow", ""),
            ("Notepad", r"C:\Windows\System32\notepad.exe"),
            ("Qt5QWindowIcon", r"C:\Program Files\SpeedCrunch\speedcrunch.exe"),
            ("Chrome_WidgetWin_1", r"C:\jeux\Calculator.exe"),
            ("XLMAIN", r"C:\Program Files\LibreOffice\program\scalc.exe"),
        ] {
            assert!(!known(class, exe), "{class} {exe}");
        }
    }
}
