# « Remplacer celle de Windows » avec toutes les calculatrices présentes ici : l'ancienne, la récente, et chaque façon de les ouvrir.
param([string]$Captures = 'captures')
. "$PSScriptRoot/depart.ps1"
Add-Type -TypeDefinition @'
using System; using System.Text; using System.Threading; using System.Diagnostics; using System.Runtime.InteropServices;
public static class Cal {
  delegate bool E(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(E e, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, int a, out int v, int n);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  static string T(IntPtr h) { var s = new StringBuilder(99); GetWindowText(h, s, 99); return s.ToString(); }
  static string C(IntPtr h) { var s = new StringBuilder(99); GetClassName(h, s, 99); return s.ToString(); }
  // Calculatrice de Windows visible à l'écran.
  public static IntPtr Vue() { IntPtr r = IntPtr.Zero; EnumWindows((h, l) => { if (!IsWindowVisible(h)) return true; int k; DwmGetWindowAttribute(h, 14, out k, 4); if (k != 0) return true;
      var c = C(h); if (c == "CalcFrame" || c == "ApplicationFrameWindow" && T(h) == "Calculator") { r = h; return false; } return true; }, IntPtr.Zero); return r; }
  // Attend Calco devant. Renvoie : temps avant Calco, puis temps pendant lequel l'autre s'est vue. -1 si Calco ne vient pas.
  public static int[] Suivre(int max) { var s = Stopwatch.StartNew(); double vu = 0, avant = 0; int venu = -1; while (s.ElapsedMilliseconds < max) { double t = s.Elapsed.TotalMilliseconds; if (Vue() != IntPtr.Zero) vu += t - avant; avant = t;
      if (venu < 0 && C(GetForegroundWindow()) == "CalcoWindow") venu = (int)t; if (venu >= 0 && t > venu + 1500) break; Thread.Sleep(4); } return new[] { venu, (int)vu }; }
  public static string Devant() { return C(GetForegroundWindow()); }
}
'@
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
function Depart { (Get-ItemProperty $run -ErrorAction SilentlyContinue).Calco }
function Veille { Fenetre 'CalcoVeille' }
function Fermer { while (($w = Fenetre 'CalcoWindow') -ne [IntPtr]::Zero) { [void][Mes]::PostMessage($w, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Start-Sleep -Milliseconds 200 } }
function Nettoyer { Get-Process CalculatorApp, Calculator, win32calc, calc1 -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep -Milliseconds 700 }
function Calcos { $n = 0; foreach ($q in Get-Process Calco -ErrorAction SilentlyContinue) { if ($q.MainWindowHandle -ne [IntPtr]::Zero) { $n++ } }; $n }
function Bouton { $script:h = Fenetre 'CalcoWindow'; [void][Mes]::SetForegroundWindow($h); Clic 123 23; Start-Sleep -Milliseconds 700; Clic 290 528; Start-Sleep -Milliseconds 700 }
New-Item -Force $cle | Out-Null; Regler 'NotesVues' $numero; Regler 'Auto' 0
Write-Host "Windows : $((Get-CimInstance Win32_OperatingSystem).Caption) $([Environment]::OSVersion.Version)"
if ([Mes]::GetShellWindow() -eq [IntPtr]::Zero) { Start-Process explorer; Start-Sleep 8 }
if ((Get-CimInstance Win32_OperatingSystem).Caption -match '2025') { winget install 9WZDNCRFHVN5 --source msstore --accept-package-agreements --accept-source-agreements --silent --disable-interactivity | Out-Null }

# Cette fenêtre de premier démarrage couvre l'écran sur Windows 11.
Get-Process wwahost -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1

# Chaque façon d'ouvrir une calculatrice qui marche sur ce Windows.
$recente = powershell -NoProfile -Command 'Get-AppxPackage *WindowsCalculator* | Select-Object -First 1 PackageFullName, PackageFamilyName | ConvertTo-Json' | ConvertFrom-Json
$facons = [ordered]@{ 'calc.exe' = { Start-Process calc.exe }; 'calculator:' = { Start-Process 'calculator:' }; 'touche du clavier' = { [Mes]::Tap(0xB7) } }
if ($recente) { Write-Host "Récente : $($recente.PackageFullName)"; $facons['menu Démarrer'] = { Start-Process explorer.exe "shell:AppsFolder\$($recente.PackageFamilyName)!App" } }
if (Test-Path C:\Windows\System32\win32calc.exe) {
    $facons['win32calc.exe'] = { Start-Process C:\Windows\System32\win32calc.exe }; $facons['win32calc.exe 32 bits'] = { Start-Process C:\Windows\SysWOW64\win32calc.exe }
    # L'ancienne remise sur Windows 10 et 11 : même programme, nom calc1.exe.
    New-Item -ItemType Directory -Force "$env:TEMP\ancienne\en-US" | Out-Null; Copy-Item C:\Windows\System32\win32calc.exe "$env:TEMP\ancienne\calc1.exe"; Copy-Item C:\Windows\System32\en-US\win32calc.exe.mui "$env:TEMP\ancienne\en-US\calc1.exe.mui" -ErrorAction SilentlyContinue
    $facons['calc1.exe'] = { Start-Process "$env:TEMP\ancienne\calc1.exe" }
}

# Coupé au départ : Windows garde sa calculatrice.
if ((Depart) -or (Veille) -ne [IntPtr]::Zero) { throw 'le remplacement est actif sans avoir été demandé' }
Start-Process calc.exe; $t = [Cal]::Suivre(6000); if ($t[0] -ge 0 -or [Cal]::Vue() -eq [IntPtr]::Zero) { throw "coupé, la calculatrice de Windows ne s'ouvre pas : $t" }
Nettoyer
# La touche du clavier ouvre quelque chose sur ce Windows ? Sinon, rien à remplacer.
[Mes]::Tap(0xB7); [void][Cal]::Suivre(6000); if ([Cal]::Vue() -eq [IntPtr]::Zero) { Write-Host "Touche du clavier : elle n'ouvre rien sur ce Windows, même sans Calco."; $facons.Remove('touche du clavier') }; Nettoyer
Start-Process calc.exe; Start-Sleep 5; $deja = [Cal]::Vue()

# Actif depuis les paramètres. Celle qui est déjà ouverte reste ouverte.
Lancer; Bouton; Photo $h "$Captures/remplacer.png"
if ((Depart) -ne "`"$exe`" /VEILLE") { Write-Host "devant : $([Cal]::Devant()), Calco $(Cadre $h), écran $([Windows.Forms.Screen]::PrimaryScreen.Bounds)" }
if ((Depart) -ne "`"$exe`" /VEILLE") { throw "départ avec Windows : $(Depart)" }
Attendre 'veille' 5 { (Veille) -ne [IntPtr]::Zero }
[void][Mes]::SetForegroundWindow($deja); Start-Sleep 2; if ([Cal]::Vue() -ne $deja) { throw 'une calculatrice déjà ouverte a été fermée' }
Nettoyer; Fermer; Start-Sleep 1
$v = Get-Process Calco; if (@($v).Count -ne 1) { throw "$(@($v).Count) programmes au lieu de la veille seule" }
Write-Host "RAM de la veille : $(Ram $v.Id) Mo."
foreach ($nom in $facons.Keys) {
    foreach ($tour in 'Calco fermé', 'Calco déjà ouvert') {
        if ($tour -eq 'Calco fermé') { Fermer } else { [void][Mes]::ShowWindow((Fenetre 'CalcoWindow'), 6); Start-Sleep -Milliseconds 400 }
        & $facons[$nom]; $t = [Cal]::Suivre(12000); $n = Calcos
        Write-Host "REMPLACER $nom, $tour : Calco devant en $($t[0]) ms, celle de Windows vue $($t[1]) ms, $n fenêtre."
        if ($t[0] -lt 0) { throw "$nom : Calco ne vient pas, devant : $([Cal]::Devant())" }
        if ([Cal]::Vue() -ne [IntPtr]::Zero) { throw "$nom : la calculatrice de Windows reste" }
        if ($n -ne 1) { throw "$nom : $n fenêtres de Calco" }
    }
}
# Cinq fois de suite, vite.
foreach ($i in 1..5) { Start-Process calc.exe; Start-Sleep -Milliseconds 250 }; Start-Sleep 5
if ((Calcos) -ne 1 -or [Cal]::Vue() -ne [IntPtr]::Zero) { throw "cinq ouvertures : $(Calcos) Calco, calculatrice $([Cal]::Vue())" }
Fermer; Start-Sleep 2; foreach ($i in 1..5) { Start-Process calc.exe; $t = [Cal]::Suivre(12000); if ($t[0] -lt 0) { throw "ouverture $i : Calco ne vient pas, devant $([Cal]::Devant()), calculatrice $([Cal]::Vue()), programmes $((Get-Process *Calc*).Name)" }; Fermer }
# Les autres programmes ne sont jamais touchés.
$n = Start-Process notepad -PassThru; Start-Process 'ms-settings:' -ErrorAction SilentlyContinue; Start-Sleep 5; if ($n.HasExited -or (Fenetre 'CalcoWindow') -ne [IntPtr]::Zero) { throw 'un autre programme a été pris pour une calculatrice' }; $n.Kill(); Get-Process SystemSettings -ErrorAction SilentlyContinue | Stop-Process -Force
$v.Refresh(); $c0 = $v.TotalProcessorTime; Start-Sleep 10; $v.Refresh(); Write-Host "Veille au repos : $(($v.TotalProcessorTime - $c0).TotalMilliseconds) ms de processeur en 10 s, RAM $(Ram $v.Id) Mo."

# Après un redémarrage de Windows, la commande de départ suffit. Une deuxième veille ne reste pas.
$v.Kill(); Start-Sleep 1; foreach ($i in 1..3) { Start-Process $exe '/VEILLE' }; Start-Sleep 2; if (@(Get-Process Calco).Count -ne 1) { throw 'plusieurs veilles' }
Start-Process calc.exe; if ([Cal]::Suivre(12000)[0] -lt 0) { throw 'après un redémarrage' }
# Ouvrir Calco relance la veille si elle a été fermée.
Fermer; Get-Process Calco | Stop-Process -Force; Start-Sleep 1; Lancer; Attendre 'veille relancée' 5 { (Veille) -ne [IntPtr]::Zero }
# Une mise à jour ferme la veille, remplace Calco, puis la relance.
$a = (Get-Process Calco).Id; $q = Start-Process $setup '/S' -PassThru -Wait; if ($q.ExitCode) { throw "mise à jour avec la veille : $($q.ExitCode)" }
Start-Sleep 1; $b = @(Get-Process Calco); if ($b.Count -ne 1 -or $b[0].Id -in $a -or (Veille) -eq [IntPtr]::Zero) { throw 'la veille ne reprend pas après une mise à jour' }
Start-Process calc.exe; if ([Cal]::Suivre(12000)[0] -lt 0) { throw 'après une mise à jour' }
Write-Host 'Autres programmes, redémarrage et mise à jour : bons.'
# Coupé : tout redevient comme avant.
Bouton; Attendre 'fin de la veille' 5 { (Veille) -eq [IntPtr]::Zero }; if (Depart) { throw 'il reste le départ avec Windows' }
Fermer; Nettoyer; Start-Process calc.exe; $t = [Cal]::Suivre(6000); if ($t[0] -ge 0 -or [Cal]::Vue() -eq [IntPtr]::Zero) { throw "coupé, la calculatrice de Windows ne revient pas : $t" }; Nettoyer
# La désinstallation ne laisse rien.
Lancer; Bouton; Attendre 'veille' 5 { (Veille) -ne [IntPtr]::Zero }
Start-Process "$dossier\Desinstaller.exe" '/S' -Wait; Attendre 'désinstallation' 20 { -not (Test-Path $exe) }; Start-Sleep 1
if ((Depart) -or (Get-Process Calco -ErrorAction SilentlyContinue)) { throw 'la désinstallation laisse la veille' }
Remove-Item $cle -Recurse -ErrorAction SilentlyContinue
Write-Host 'Remplacer celle de Windows : tous les essais sont bons.'
