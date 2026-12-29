Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Threading;
public static class B {
  [StructLayout(LayoutKind.Sequential)] public struct P { public int x, y; } [StructLayout(LayoutKind.Sequential)] public struct R { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential)] public struct BI { public int size, w, h; public short planes, bits; public int comp, img, xp, yp, used, imp; public int pad; }
  [StructLayout(LayoutKind.Sequential)] public struct I { public int cb; public IntPtr dst, pdst, psize, src, psrc; public int key; public IntPtr blend; public int flags; public IntPtr dirty; }
  [DllImport("user32.dll", SetLastError=true, CharSet=CharSet.Unicode)] static extern IntPtr CreateWindowExW(int ex, string c, string n, uint s, int x, int y, int w, int h, IntPtr p, IntPtr m, IntPtr i, IntPtr l);
  [DllImport("user32.dll", SetLastError=true)] static extern bool UpdateLayeredWindowIndirect(IntPtr h, ref I i);
  [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int c); [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr h); [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int t, uint f);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("gdi32.dll")] static extern uint GetPixel(IntPtr d, int x, int y); [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleDC(IntPtr d); [DllImport("gdi32.dll")] static extern IntPtr SelectObject(IntPtr d, IntPtr o);
  [DllImport("gdi32.dll")] static extern IntPtr CreateDIBSection(IntPtr d, ref BI b, uint u, out IntPtr bits, IntPtr s, uint o);
  static IntPtr Mem(object o) { IntPtr p = Marshal.AllocHGlobal(Marshal.SizeOf(o)); Marshal.StructureToPtr(o, p, false); return p; }
  static IntPtr Bmp(int w, int h, int color) { BI b = new BI(); b.size = 40; b.w = w; b.h = -h; b.planes = 1; b.bits = 32; IntPtr bits; IntPtr bm = CreateDIBSection(IntPtr.Zero, ref b, 0, out bits, IntPtr.Zero, 0); int[] px = new int[w*h]; for (int i = 0; i < px.Length; i++) px[i] = color; Marshal.Copy(px, 0, bits, px.Length); IntPtr dc = CreateCompatibleDC(IntPtr.Zero); SelectObject(dc, bm); return dc; }
  static string Up(IntPtr h, IntPtr dc, int w, int t, int sx, int sy, R d) { P s; s.x = w; s.y = t; P o; o.x = sx; o.y = sy; int bl = 0x01FF0000; I i = new I(); i.cb = Marshal.SizeOf(typeof(I)); i.psize = Mem(s); i.src = dc; i.psrc = Mem(o); i.blend = Mem(bl); i.flags = 2; i.dirty = Mem(d); bool ok = UpdateLayeredWindowIndirect(h, ref i); return ok + " " + (ok ? 0 : Marshal.GetLastWin32Error()); }
  static string Look(int x, int y) { Thread.Sleep(250); using (var b = new System.Drawing.Bitmap(1, 1)) using (var g = System.Drawing.Graphics.FromImage(b)) { g.CopyFromScreen(x, y, 0, 0, new System.Drawing.Size(1, 1), System.Drawing.CopyPixelOperation.SourceCopy | System.Drawing.CopyPixelOperation.CaptureBlt); return b.GetPixel(0, 0).ToString(); } }
  static R Rc(int l, int t, int r, int b) { R q; q.l = l; q.t = t; q.r = r; q.b = b; return q; }
  public static void Go() {
    int W = 340, H = 580;
    IntPtr h = CreateWindowExW(0x80008, "Static", "b", 0x80000000, 100, 50, W, H, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero); ShowWindow(h, 4);
    IntPtr t = Bmp(W, H, unchecked((int)0xFF00FFFF)); Console.WriteLine("BANDE temoin entier : " + Up(h, t, W, H, 0, 0, Rc(0, 0, W, H)) + " " + Look(200, 60));
    for (int y = 0; y < H; y += 64) { int b = Math.Min(64, H - y); IntPtr dc = Bmp(W, 64, y % 128 == 0 ? unchecked((int)0xFFFF0000) : unchecked((int)0xFF00FF00)); string r = Up(h, dc, W, H, 0, -y, Rc(0, y, W, y + b)); Console.WriteLine("BANDE decalage negatif " + y + " : " + r + " pixel " + Look(200, 50 + y + 20)); }
    Console.WriteLine("BANDE pixels finaux : " + Look(200, 60) + " " + Look(200, 140) + " " + Look(200, 200) + " " + Look(200, 600));
    IntPtr c = Bmp(100, 40, unchecked((int)0xFF0000FF)); Console.WriteLine("BANDE petit rectangle : " + Up(h, c, W, H, -120, -300, Rc(120, 300, 220, 340)) + " dedans " + Look(100 + 150, 50 + 320) + " dehors " + Look(100 + 60, 50 + 320));
    SetWindowPos(h, IntPtr.Zero, 0, 0, 900, 700, 0x16); IntPtr e = Bmp(900, 64, unchecked((int)0xFFFFFFFF)); Console.WriteLine("BANDE agrandie : " + Up(h, e, 900, 700, 0, -600, Rc(0, 600, 900, 664)) + " dedans " + Look(800, 50 + 630) + " ancien " + Look(200, 60)); R z; GetWindowRect(h, out z); Console.WriteLine("BANDE taille " + (z.r - z.l) + " " + (z.b - z.t));
  }
}
'@
[B]::Go()
