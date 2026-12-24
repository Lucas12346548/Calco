; Installateur de Calco, fait avec Inno Setup.
; ISCC /DVersion=1.1.1 installer\calco.iss
#ifndef Version
  #error Il manque /DVersion=X.X.X
#endif

[Setup]
AppId=Calco
AppName=Calco
AppVersion={#Version}
AppVerName=Calco {#Version}
AppPublisher=Lucas12346548
AppPublisherURL=https://github.com/Lucas12346548/Calco
AppSupportURL=https://github.com/Lucas12346548/Calco/issues
AppUpdatesURL=https://github.com/Lucas12346548/Calco/releases
AppCopyright=Copyright (c) 2026 Lucas12346548, licence MIT
VersionInfoVersion={#Version}.0
VersionInfoDescription=Installation de Calco
; Dans le compte de l'utilisateur, sans droits administrateur.
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\Calco
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
DisableWelcomePage=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=..\dist
OutputBaseFilename=Calco-{#Version}-Installateur
SetupIconFile=..\assets\calco.ico
UninstallDisplayIcon={app}\Calco.exe
UninstallDisplayName=Calco
WizardStyle=modern
WizardImageFile=bandeau.bmp
WizardSmallImageFile=logo.bmp
; Calco se ferme par le code plus bas, sans le gestionnaire de redémarrage de Windows.
CloseApplications=no
Compression=zip
SolidCompression=no

[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"

[Messages]
fr.WelcomeLabel1=Installer Calco
fr.WelcomeLabel2=Calco est une calculatrice légère pour Windows 10 et 11.%n%nElle s'installe dans ton compte, sans droits administrateur.
fr.FinishedHeadingLabel=Calco est installé
fr.FinishedLabel=Tu le retrouves dans le menu Démarrer.

[Tasks]
Name: "bureau"; Description: "Mettre un raccourci sur le bureau"

[InstallDelete]
; Restes de l'ancien installateur, versions 1.0.0 et 1.1.0.
Type: files; Name: "{app}\Desinstaller.exe"

[Files]
Source: "..\dist\Calco.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\Calco-maj.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Calco"; Filename: "{app}\Calco.exe"
Name: "{userdesktop}\Calco"; Filename: "{app}\Calco.exe"; Tasks: bureau; Check: not Relancer

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\Calco"; Flags: deletekey
Root: HKCU; Subkey: "Software\Calco"; Flags: uninsdeletekey

[Run]
Filename: "{app}\Calco.exe"; Description: "Ouvrir Calco"; Flags: postinstall nowait skipifsilent
; Mise à jour lancée depuis Calco : il se rouvre à la fin.
Filename: "{app}\Calco.exe"; Flags: nowait; Check: Relancer

[UninstallDelete]
Type: filesandordirs; Name: "{localappdata}\Calco"
; Dossier créé par l'ancien installateur : Inno Setup ne l'enlève pas de lui même.
Type: dirifempty; Name: "{app}"

[Code]
function Relancer: Boolean;
var
  i: Integer;
begin
  Result := False;
  if not WizardSilent then
    Exit;
  for i := 1 to ParamCount do
    if CompareText(ParamStr(i), '/RELANCER') = 0 then
      Result := True;
end;

{ Demande à Calco de se fermer, comme un clic sur la croix. }
procedure FermerCalco;
var
  Fenetre: HWND;
  Essais: Integer;
begin
  for Essais := 1 to 20 do
  begin
    Fenetre := FindWindowByClassName('CalcoWindow');
    if Fenetre = 0 then
      Break;
    PostMessage(Fenetre, 16, 0, 0);
    Sleep(200);
  end;
  Sleep(400);
end;

{ Un programme qui vient de se fermer garde son fichier un court instant. }
function Liberer(Nom: String): Boolean;
var
  Fichier: String;
  Essais: Integer;
begin
  Fichier := ExpandConstant('{app}\') + Nom;
  Result := not FileExists(Fichier);
  for Essais := 1 to 40 do
  begin
    if Result then
      Break;
    Result := DeleteFile(Fichier);
    if not Result then
      Sleep(250);
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  FermerCalco;
  if Liberer('Calco.exe') and Liberer('Calco-maj.exe') then
    Result := ''
  else
    Result := 'Calco est encore ouvert. Ferme-le, puis recommence.';
end;

function InitializeUninstall: Boolean;
begin
  FermerCalco;
  Result := True;
end;
