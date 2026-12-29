# Fonctions communes aux essais : souris, clavier, fenêtres et captures.
if (-not ('Mes' -as [type])) {
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Threading; using System.Diagnostics; using System.Text;
public static class Mes {
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int ChangeDisplaySettings(ref DEVMODE m, int f);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern bool EnumDisplaySettings(string d, int n, ref DEVMODE m);
  [DllImport("kernel32.dll")] public static extern bool QueryProcessCycleTime(IntPtr h, out ulong c);
  [StructLayout(LayoutKind.Sequential)] public struct R { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] public struct DEVMODE {
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string name; public short v, dv, size, extra; public int fields, x, y, o, fo; public short c, du, yr, tt, co;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string form; public short logpix; public int bpp, w, h, flags, freq, a, b2, c2, d, e, f, g, h2; }
  public static string Screen(int w, int h) { var m = new DEVMODE(); m.size = (short)Marshal.SizeOf(m); EnumDisplaySettings(null, -1, ref m); m.w = w; m.h = h; m.fields = 0x180000; int r = ChangeDisplaySettings(ref m, 0); return w + "x" + h + " : " + r; }
  [DllImport("user32.dll")] static extern bool SystemParametersInfo(uint a, uint b, IntPtr c, uint f);
  [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, string l, uint f, uint t, out IntPtr r);
  // Un serveur Windows coupe les animations. Un PC normal les garde.
  public static void Animations() { SystemParametersInfo(0x1043, 0, (IntPtr)1, 3); }
  public static bool Topmost(IntPtr h) { return (GetWindowLong(h, -20) & 8) != 0; }
  public static void ColorsChanged() { IntPtr r; SendMessageTimeout((IntPtr)0xffff, 0x1A, IntPtr.Zero, "ImmersiveColorSet", 2, 2000, out r); }
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] static extern int GetGuiResources(IntPtr p, int k);
  public static int Gdi(IntPtr p) { return GetGuiResources(p, 0) + GetGuiResources(p, 1); }
  // Clics, touches et molette au hasard, partout sauf sur Réduire et Fermer.
  public static int Monkey(IntPtr h, int seconds, int seed) {
    var a = new Random(seed); var s = Stopwatch.StartNew(); int n = 0; string k = "0123456789+-*/^(),%!prhtscf=\r\b\x1b\x1a\x19";
    while (s.Elapsed.TotalSeconds < seconds) {
      int q = a.Next(10);
      if (q < 4) { int y = a.Next(8, 572), x = a.Next(8, y < 46 ? 150 : 332); double z = Zoom(h); Move(h, x * z, y * z); mouse_event(2,0,0,0,UIntPtr.Zero); Thread.Sleep(a.Next(12)); mouse_event(4,0,0,0,UIntPtr.Zero); }
      else if (q < 8) PostMessage(h, 0x102, (IntPtr)k[a.Next(k.Length)], IntPtr.Zero);
      else if (q < 9) PostMessage(h, 0x20A, (IntPtr)((a.Next(-3, 4) * 120) << 16), IntPtr.Zero);
      else PostMessage(h, 0x100, (IntPtr)new[] { 0x21, 0x22, 0x23, 0x24, 0x26, 0x28, 0x2E, 0x78, 0x25, 0x27, 0x25, 0x70 }[a.Next(12)], IntPtr.Zero);
      Thread.Sleep(a.Next(25)); n++; }
    return n; }
  [DllImport("user32.dll")] static extern void keybd_event(byte v, byte s, uint f, UIntPtr e);
  // Vraie touche du clavier, vue par tout Windows.
  public static void Tap(byte v) { keybd_event(v, 0, 1, UIntPtr.Zero); Thread.Sleep(40); keybd_event(v, 0, 3, UIntPtr.Zero); }
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern IntPtr GetShellWindow();
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int t, bool r);
  // Taille de Calco par rapport à sa taille de base.
  public static double Zoom(IntPtr h) { R r; GetWindowRect(h, out r); return (r.r - r.l) / 340.0; }
  // Glisse la souris, bouton enfoncé, depuis un point de la fenêtre.
  public static void Drag(IntPtr h, double x, double y, int dx, int dy) { R r; GetWindowRect(h, out r); int a = r.l + (int)x, b = r.t + (int)y; SetCursorPos(a, b); Thread.Sleep(80); mouse_event(2,0,0,0,UIntPtr.Zero); Thread.Sleep(80);
    for (int i = 1; i <= 10; i++) { SetCursorPos(a + dx * i / 10, b + dy * i / 10); Thread.Sleep(25); } Thread.Sleep(80); mouse_event(4,0,0,0,UIntPtr.Zero); Thread.Sleep(150); }
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr h);
  public static void Double(IntPtr h, double x, double y) { Move(h, x, y); Thread.Sleep(60); for (int i = 0; i < 2; i++) { mouse_event(2,0,0,0,UIntPtr.Zero); Thread.Sleep(20); mouse_event(4,0,0,0,UIntPtr.Zero); Thread.Sleep(60); } }
  // Maj et une touche, comme au clavier.
  public static void Maj(byte v) { keybd_event(0x10, 0, 0, UIntPtr.Zero); Thread.Sleep(30); keybd_event(v, 0, 1, UIntPtr.Zero); Thread.Sleep(30); keybd_event(v, 0, 3, UIntPtr.Zero); Thread.Sleep(30); keybd_event(0x10, 0, 2, UIntPtr.Zero); Thread.Sleep(120); }
  // Touche Windows et une flèche.
  public static void Win(byte v) { keybd_event(0x5B, 0, 1, UIntPtr.Zero); Thread.Sleep(60); keybd_event(v, 0, 1, UIntPtr.Zero); Thread.Sleep(60); keybd_event(v, 0, 3, UIntPtr.Zero); Thread.Sleep(60); keybd_event(0x5B, 0, 3, UIntPtr.Zero); Thread.Sleep(200); }
  // Formes, plein écran, clics et touches au hasard.
  public static int Secoue(IntPtr h, int seconds, int seed) {
    var a = new Random(seed); var s = Stopwatch.StartNew(); int n = 0; string k = "0123456789+-*/(),%!htscf=\r\b\x1b";
    while (s.Elapsed.TotalSeconds < seconds) {
      int q = a.Next(12); R r; GetWindowRect(h, out r);
      if (q < 3) { if (IsZoomed(h)) ShowWindow(h, 9); MoveWindow(h, a.Next(-50, 300), a.Next(0, 200), a.Next(238, 1000), a.Next(343, 740), true); }
      else if (q == 3) ShowWindow(h, IsZoomed(h) ? 9 : 3);
      else if (q == 4 && a.Next(6) == 0) { ShowWindow(h, 6); Thread.Sleep(50); ShowWindow(h, 9); }
      else if (q < 8) { int w = r.r - r.l, t = r.b - r.t; Move(h, a.Next(8, w - 8), a.Next(Math.Min(t - 20, t / 9), t - 8)); mouse_event(2,0,0,0,UIntPtr.Zero); Thread.Sleep(a.Next(12)); mouse_event(4,0,0,0,UIntPtr.Zero); }
      else PostMessage(h, 0x102, (IntPtr)k[a.Next(k.Length)], IntPtr.Zero);
      Thread.Sleep(a.Next(30)); n++; }
    return n; }
  // Ctrl et une touche, comme au clavier.
  public static void Ctrl(byte v) { keybd_event(0x11, 0, 0, UIntPtr.Zero); Thread.Sleep(30); keybd_event(v, 0, 0, UIntPtr.Zero); Thread.Sleep(30); keybd_event(v, 0, 2, UIntPtr.Zero); Thread.Sleep(30); keybd_event(0x11, 0, 2, UIntPtr.Zero); Thread.Sleep(120); }
  public static string Title(IntPtr h) { var s = new StringBuilder(200); GetWindowText(h, s, 200); return s.ToString(); }
  // Temps en millisecondes avant que la fenêtre soit visible.
  public static double Wait(string c, Stopwatch s, int max) { while (s.ElapsedMilliseconds < max) { var h = FindWindow(c, null); if (h != IntPtr.Zero && IsWindowVisible(h)) return s.Elapsed.TotalMilliseconds; Thread.SpinWait(2000); } return -1; }
  public static double WaitTitle(IntPtr h, string t, Stopwatch s, int max) { while (s.ElapsedMilliseconds < max) { if (Title(h) == t) return s.Elapsed.TotalMilliseconds; Thread.SpinWait(2000); } return -1; }
  public static void Move(IntPtr h, double x, double y) { R r; GetWindowRect(h, out r); SetCursorPos(r.l + (int)x, r.t + (int)y); }
  public static void Click(IntPtr h, double x, double y) { Move(h, x, y); Thread.Sleep(30); mouse_event(2,0,0,0,UIntPtr.Zero); Thread.Sleep(30); mouse_event(4,0,0,0,UIntPtr.Zero); }
  // Balaie les touches pendant n secondes, comme une souris qui passe dessus.
  public static void Sweep(IntPtr h, int seconds) { var s = Stopwatch.StartNew(); int i = 0; while (s.Elapsed.TotalSeconds < seconds) { Move(h, 30 + (i*7)%280, 270 + ((i*7)/280*64)%300); i++; Thread.Sleep(8); } }
  public static void Keys(IntPtr h, string t, int ms) { foreach (char c in t) { PostMessage(h, 0x102, (IntPtr)c, IntPtr.Zero); Thread.Sleep(ms); } }
  public static void Key(IntPtr h, int k) { PostMessage(h, 0x100, (IntPtr)k, IntPtr.Zero); }
}
'@
}
[void][Mes]::SetProcessDpiAwarenessContext([IntPtr](-4))
Add-Type -AssemblyName System.Drawing
function Attendre($quoi, $secondes, $test) {
    $fin = (Get-Date).AddSeconds($secondes)
    while (-not (& $test)) {
        if ((Get-Date) -gt $fin) {
            Get-Process *Calco* | ForEach-Object { Write-Host "ENCORE OUVERT $($_.Name)" }
            if ($dossier) { Get-ChildItem $dossier -Recurse -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "RESTE $($_.FullName)" } }
            Write-Host "::error::$quoi : trop long"
            throw "$quoi : trop long"
        }
        Start-Sleep -Milliseconds 100
    }
}
# Mémoire privée d'un programme : le chiffre du Gestionnaire des tâches, en Mo.
function Ram($id) { [math]::Round((Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$id").WorkingSetPrivate / 1MB, 2) }
# Place et taille d'une fenêtre, en une ligne facile à comparer.
function Cadre($h) { $r = New-Object Mes+R; [void][Mes]::GetWindowRect($h, [ref]$r); "$($r.l) $($r.t) $($r.r - $r.l) $($r.b - $r.t)" }
function Fenetre($classe) { [Mes]::FindWindow($classe, [NullString]::Value) }
function Photo($h, $fichier) {
    $r = New-Object Mes+R; [void][Mes]::GetWindowRect($h, [ref]$r)
    $b = New-Object Drawing.Bitmap ($r.r - $r.l), ($r.b - $r.t)
    $g = [Drawing.Graphics]::FromImage($b); $g.CopyFromScreen($r.l, $r.t, 0, 0, $b.Size); $g.Dispose()
    $b.Save($fichier, [Drawing.Imaging.ImageFormat]::Png); $b.Dispose()
}
