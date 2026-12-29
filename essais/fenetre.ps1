# La fenêtre de Calco sur un vrai Windows : toutes les formes, plein écran, moitié d'écran, définitions d'écran, mémoire de la place.
param([string]$Captures = 'captures')
. "$PSScriptRoot/depart.ps1"
New-Item -Force $cle | Out-Null; Regler 'NotesVues' $numero; Regler 'Auto' 0; Regler 'Animations' 1
foreach ($n in 'X', 'Y', 'Largeur', 'Hauteur', 'Plein', 'Taille') { Remove-ItemProperty $cle $n -ErrorAction SilentlyContinue }
$suppr = 0x2E; $copier = "$([char]3)"
function Nombres { (Cadre $h).Split(' ') | ForEach-Object { [int]$_ } }
function Ecran { [Windows.Forms.Screen]::PrimaryScreen.WorkingArea }
function Forme($x, $y, $l, $t) { [void][Mes]::MoveWindow($h, $x, $y, $l, $t, $true); Start-Sleep -Milliseconds 350 }
# Même calcul que Calco : où est chaque touche dans cette fenêtre ?
function Plan {
    $r = Nombres; $l = $r[2]; $t = $r[3]
    $s = [math]::Min($l / 340, $t / 580); if ($s -lt 1) { $s = [math]::Max($s, [math]::Min(1.0, [math]::Min($l / 340, $t / 490))) }
    $l /= $s; $t /= $s; $c = if ($l -ge 680) { $l - 340 } else { $l }; $plus = [math]::Max(0.0, [math]::Min(140.0, ($t - 580) * 0.35))
    @{ s = $s; l = $l; t = $t; c = $c; haut = 252 + $plus; kl = ($c - 52) / 4; kt = ($t - 300 - $plus) / 5 }
}
function Frappe($texte) {
    $g = Plan
    foreach ($k in $texte.ToCharArray()) {
        $i = 'C(%/789*456-123+_0,='.IndexOf($k); $x = 14 + ($i % 4) * ($g.kl + 8) + $g.kl / 2; $y = $g.haut + [math]::Floor($i / 4) * ($g.kt + 8) + $g.kt / 2
        Clic ($x * $g.s) ($y * $g.s)
    }
}
# Boutons du haut à droite, depuis le bord : 0 fermer, 1 plein écran, 2 réduire.
function Bouton($n) { $g = Plan; Clic (($g.l - 22 - 29 * $n) * $g.s) (23 * $g.s); Start-Sleep -Milliseconds 600 }
function Reglages { $g = Plan; Clic (123 * $g.s) (23 * $g.s); Start-Sleep -Milliseconds 700 }
function Egal($quoi, $a, $b, $marge = 2) { if ([math]::Abs($a - $b) -gt $marge) { Photo $h "$Captures/echec.png"; throw "$quoi : $a au lieu de $b, fenêtre $(Cadre $h)" } }
function Pareil($quoi, $attendu) { if ((Cadre $h) -ne $attendu) { throw "$quoi : $(Cadre $h) au lieu de $attendu" } }
Lancer

# Déplacer, puis retrouver la même place.
[Mes]::Drag($h, 215, 22, -150, -40); $a = Cadre $h; if ($a -match '^0 0') { throw 'la fenêtre ne bouge pas' }
Quitter; Lancer; Pareil 'place' $a
Quitter; Regler 'X' 90000; Regler 'Y' 90000; Lancer; $z = Ecran; $r = Nombres
if ($r[0] -lt $z.Left -or $r[1] -lt $z.Top -or $r[0] + $r[2] -gt $z.Right -or $r[1] + $r[3] -gt $z.Bottom) { throw "écran disparu : fenêtre à $r" }

# Tirer chaque bord et chaque coin : largeur et hauteur sont libres.
Forme 200 60 340 580
foreach ($e in @(@(336, 300, 90, 0, 90, 0), @(170, 578, 0, 50, 0, 50), @(1, 300, -80, 0, 80, 0), @(170, 1, 0, -30, 0, 30), @(334, 574, 160, -60, 160, -60), @(4, 574, -40, 40, 40, 40), @(2, 8, 30, 20, -30, -20), @(337, 8, 40, 20, 40, -20))) {
    Forme 200 60 340 580; [Mes]::Drag($h, $e[0], $e[1], $e[2], $e[3]); $r = Nombres
    Egal "tirer depuis $($e[0]) $($e[1]), largeur" $r[2] (340 + $e[4]) 4; Egal "tirer depuis $($e[0]) $($e[1]), hauteur" $r[3] (580 + $e[5]) 4
}
Forme 100 40 340 580; [Mes]::Drag($h, 334, 574, -300, -400); $r = Nombres; Egal 'plus petite largeur' $r[2] 238; Egal 'plus petite hauteur' $r[3] 343
Write-Host 'Bords et coins : libres, avec une plus petite taille.'

# Beaucoup de formes : les touches répondent là où elles sont dessinées.
$i = 0
foreach ($f in @(@(340, 580), @(238, 343), @(300, 700), @(340, 500), @(500, 580), @(660, 420), @(700, 400), @(720, 600), @(1000, 700), @(1010, 360), @(420, 720), @(620, 720))) {
    $i++; Forme 4 4 $f[0] $f[1]; $r = Nombres; Egal 'largeur demandée' $r[2] $f[0]; Egal 'hauteur demandée' $r[3] $f[1]
    [Mes]::Key($h, $suppr); Frappe 'C789*456-123+0,5='; Touches $copier; Voir '359661,5' "touches, fenêtre $($f[0]) x $($f[1])"
    [void][Mes]::SetCursorPos(1020, 760); Start-Sleep -Milliseconds 500; Photo $h "$Captures/forme-$i.png"
}
Start-Sleep 1; Write-Host "Douze formes : bonnes. RAM au repos après : $(Ram $p.Id) Mo."
# Réglages et historique dans une fenêtre large : le clavier marche toujours à côté.
Forme 4 4 1000 580; Reglages; [Mes]::Key($h, $suppr); Frappe '7*8='; Touches $copier; Voir '56' 'clavier à côté des réglages'
$avant = Valeur 'Garder'; Clic (1000 - 340 + 290) 432; if ((Valeur 'Garder') -eq $avant) { throw 'réglage dans la colonne de droite' }; Clic (1000 - 340 + 290) 432; Photo $h "$Captures/large-reglages.png"
Touches $echap; Start-Sleep -Milliseconds 400; [Mes]::Key($h, $suppr); Clic (1000 - 170) 125; Touches $copier; Voir '56' 'historique dans la colonne de droite'

# Plein écran : bouton, F11, double clic, réglages gardés, et retour à la forme d'avant.
Forme 120 40 420 620; $a = Cadre $h; $z = Ecran; $g0 = [Mes]::Gdi($p.Handle)
Bouton 1; $r = Nombres; Write-Host "Plein écran : $r, écran libre : $z"
[void][Mes]::SetCursorPos(1020, 5); Start-Sleep 1; Photo $h "$Captures/plein.png"; Write-Host "RAM en plein écran, au repos : $(Ram $p.Id) Mo."
function Plein($quoi) { if (-not [Mes]::IsZoomed($h)) { Photo $h "$Captures/echec.png"; throw "$quoi : pas en plein écran" }; $z = Ecran; $r = Nombres; Egal "$quoi, largeur" $r[2] $z.Width 0; Egal "$quoi, hauteur" $r[3] $z.Height 1; Egal "$quoi, bord" $r[0] $z.Left 0 }
Plein 'bouton'
[Mes]::Key($h, $suppr); Frappe 'C78+9*(6'; Touches ")`r$copier"; Voir '132' 'touches en plein écran'
$pic = 0; foreach ($k in 1..10) { foreach ($t in 's', $echap, 't', $echap, 'c', 'f', '7', '+', 'c', 'f') { Touches $t; Start-Sleep -Milliseconds 40 }; $pic = [math]::Max($pic, (Ram $p.Id)) }; Start-Sleep 2
Write-Host "RAM en plein écran, pendant les animations : $pic Mo, puis $(Ram $p.Id) Mo au repos."
Reglages; [void][Mes]::SetCursorPos(1020, 5); Start-Sleep -Milliseconds 500; Photo $h "$Captures/plein-reglages.png"; Touches $echap
Quitter; Lancer; Plein 'après un redémarrage'
Bouton 1; Pareil 'retour du plein écran' $a; Photo $h "$Captures/retour.png"
[Mes]::Key($h, 0x7A); Start-Sleep -Milliseconds 600; Plein 'F11'; [Mes]::Key($h, 0x7A); Start-Sleep -Milliseconds 600; Pareil 'F11 deux fois' $a
[Mes]::Double($h, 240, 22); Start-Sleep -Milliseconds 700; Plein 'double clic'; [Mes]::Double($h, 500, 22); Start-Sleep -Milliseconds 700; Pareil 'double clic deux fois' $a
Bouton 1; Bouton 2; if (-not [Mes]::IsIconic($h)) { throw 'réduire depuis le plein écran' }; [void][Mes]::ShowWindow($h, 9); Start-Sleep -Milliseconds 700; Plein 'après réduire et rouvrir'
[void][Mes]::ShowWindow($h, 6); Start-Sleep -Milliseconds 400; Quitter; Lancer; Plein 'fermé pendant qu il était réduit'
# Une autre fenêtre passe devant, puis s'en va : l'image revient entière.
$n = Start-Process notepad -PassThru; Start-Sleep 2; $n.Kill(); Start-Sleep 1; Photo $h "$Captures/plein-apres.png"
[Mes]::Ctrl(0x30); Start-Sleep -Milliseconds 600; Pareil 'Ctrl 0 en plein écran' $a; [Mes]::Ctrl(0x30); $r = Nombres; Egal 'Ctrl 0' $r[2] 340 0; Egal 'Ctrl 0, hauteur' $r[3] 580 0
Write-Host 'Plein écran : bouton, F11, double clic, redémarrage, retour, bon.'

# Tirer le haut depuis le plein écran rend la fenêtre. La tirer contre un bord la colle sur la moitié de l'écran.
Forme 120 40 340 580; Bouton 1; [Mes]::Drag($h, 500, 22, 60, 120); if ([Mes]::IsZoomed($h)) { throw 'tirer le haut ne sort pas du plein écran' }; $r = Nombres; Egal 'sortie du plein écran, largeur' $r[2] 340 0
Forme 300 60 340 580; [Mes]::Drag($h, 215, 22, -520, 200); Start-Sleep 1; Write-Host "Collée à gauche avec la souris : $(Cadre $h)"; [void][Mes]::SetCursorPos(1020, 5); Start-Sleep -Milliseconds 300; Photo $h "$Captures/collee.png"
Forme 300 60 340 580; [Mes]::Drag($h, 215, 22, 0, -90); Start-Sleep 1; Write-Host "Tirée tout en haut : $(Cadre $h), plein écran : $([Mes]::IsZoomed($h))"; if ([Mes]::IsZoomed($h)) { [Mes]::Key($h, 0x7A); Start-Sleep -Milliseconds 600 }
Forme 300 60 340 580; [Mes]::Win(0x27); Start-Sleep 1; Write-Host "Windows et flèche droite : $(Cadre $h)"; [Mes]::Key($h, $suppr); Frappe 'C96/8='; Touches $copier; Voir '12' 'touches après le collage'
Quitter; Lancer; Forme 300 60 340 580

# Ctrl et plus, moins, 0, molette, et les boutons des réglages gardent la forme.
Forme 300 40 340 580; Touches '97'; [Mes]::Ctrl(0x30); Touches $copier; Voir '97' 'Ctrl 0 n écrit rien'
[void][Mes]::PostMessage($h, 0x20A, [IntPtr]((120 -shl 16) + 8), [IntPtr]::Zero); Start-Sleep -Milliseconds 300; $r = Nombres; Egal 'Ctrl et molette' $r[2] 374 1
[Mes]::Ctrl(0x6D); $r = Nombres; Egal 'Ctrl moins' $r[2] 340 1
Forme 200 40 600 500; [Mes]::Ctrl(0x6D); $r = Nombres; Egal 'Ctrl moins garde la forme' ($r[2] / $r[3]) 1.2 0.02
Forme 300 40 340 580; Clic 123 23; Start-Sleep -Milliseconds 600; Clic 300 348; Start-Sleep -Milliseconds 500; $r = Nombres; Egal 'bouton plus' $r[2] 374 1
[Mes]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 40; [Mes]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 500; $r = Nombres; Egal 'deux clics au même endroit sur plus' $r[2] 408 1
$z = Ecran; foreach ($k in 1..30) { [Mes]::Ctrl(0x6B) }; $r = Nombres; if ($r[3] -gt $z.Height -or $r[2] -gt $z.Width -or $r[1] -lt $z.Top -or $r[1] + $r[3] -gt $z.Bottom) { throw "plus grande taille : $r dans $z" }
foreach ($k in 1..30) { [Mes]::Ctrl(0x6D) }; $r = Nombres; Egal 'plus petite taille' $r[2] 238 1; [Mes]::Ctrl(0x30); Touches $echap
# Une ancienne taille en pour cent, d'avant la 1.6.0, est reprise.
Quitter; foreach ($n in 'Largeur', 'Hauteur', 'Plein') { Remove-ItemProperty $cle $n }; Regler 'Taille' 120; Lancer; $r = Nombres; Egal 'ancienne taille' $r[2] 408 1
foreach ($v in @(@(0, 0), @(-1, 5), @(100, 90000000))) { Quitter; Regler 'Largeur' $v[0]; Regler 'Hauteur' $v[1]; Lancer; $r = Nombres; if ($r[2] -lt 200 -or $r[3] -lt 200) { throw "taille abîmée : $r" } }
Write-Host 'Ctrl, molette, boutons et anciens réglages : bons.'

# Changer la définition de l'écran, Calco ouvert : il reste entier, et le plein écran suit.
Quitter; foreach ($n in 'Largeur', 'Hauteur', 'Plein', 'X', 'Y') { Remove-ItemProperty $cle $n -ErrorAction SilentlyContinue }; Regler 'Taille' 100; Lancer
foreach ($d in @(@(1920, 1080), @(1280, 720), @(2560, 1440), @(3840, 2160), @(800, 600), @(1024, 768))) {
    $e = [Mes]::Screen($d[0], $d[1]); Start-Sleep 2; if ($e -notmatch ': 0$') { Write-Host "Écran $e, définition absente ici"; continue }
    $z = Ecran; $r = Nombres; if ($r[0] -lt $z.Left -or $r[1] -lt $z.Top -or $r[0] + $r[2] -gt $z.Right -or $r[1] + $r[3] -gt $z.Bottom) { throw "écran $e : fenêtre $r dans $z" }
    Bouton 1; Plein "écran $e"; [Mes]::Key($h, $suppr); Frappe 'C12*3='; Touches $copier; Voir '36' "touches, écran $e"
    $s = [Diagnostics.Stopwatch]::StartNew(); $c = $p.TotalProcessorTime; foreach ($t in 't', $echap, 's', $echap) { Touches $t; Start-Sleep -Milliseconds 500 }; $p.Refresh(); $c = ($p.TotalProcessorTime - $c).TotalMilliseconds
    [void][Mes]::SetCursorPos(5, 5); Start-Sleep 1; Write-Host "Écran $e, plein écran $(Cadre $h) : RAM $(Ram $p.Id) Mo, processeur $([int]$c) ms pour quatre panneaux."; Photo $h "$Captures/ecran-$($d[0]).png"; Bouton 1
}
Write-Host 'Définitions d écran : bonnes.'

# Une minute de formes, de clics et de touches au hasard.
$g0 = [Mes]::Gdi($p.Handle); $n = [Mes]::Secoue($h, 60, 11); Start-Sleep 2
if ($p.HasExited -or -not $p.Responding) { throw 'Calco ne tient pas les formes au hasard' }
if ([Mes]::IsIconic($h) -or [Mes]::IsZoomed($h)) { [void][Mes]::ShowWindow($h, 9); Start-Sleep 1 }; if ([Mes]::IsZoomed($h)) { [void][Mes]::ShowWindow($h, 9); Start-Sleep 1 }
Forme 200 40 340 580; Touches "$echap$echap$echap$echap$echap"; Start-Sleep -Milliseconds 500; [Mes]::Key($h, $suppr); Touches "12*12`r$copier"; Voir '144' 'après les formes au hasard'
Start-Sleep 2; Write-Host "Formes au hasard : $n actions en 60 s, objets graphiques $g0 puis $([Mes]::Gdi($p.Handle)), RAM $(Ram $p.Id) Mo."
if ([Mes]::Gdi($p.Handle) - $g0 -gt 5) { throw 'fuite d objets graphiques' }
Quitter; Remove-Item $cle -Recurse -ErrorAction SilentlyContinue
Write-Host 'Fenêtre : tous les essais sont bons.'
