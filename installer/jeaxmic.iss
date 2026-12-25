; JeaxMic setup. Build with: python scripts/build_setup.py
; Installs for the current user only. Windows asks for administrator rights only
; when VB-CABLE is missing, because a driver needs them.
#ifndef Version
  #error Build with scripts/build_setup.py, which passes the version
#endif

[Setup]
AppId={{6B0E5B53-7E0B-4C55-9D3B-2D5C1F0A7E61}
AppName=JeaxMic
AppVersion={#Version}
AppVerName=JeaxMic {#Version}
AppPublisher=jeaxwd
AppPublisherURL=https://jeaxtech.org
AppSupportURL=https://jeaxtech.org
AppUpdatesURL=https://jeaxtech.org/apps/jeaxmic
AppCopyright=jeaxwd, jeaxtech.org
VersionInfoVersion={#Version}
VersionInfoDescription=JeaxMic Setup
VersionInfoCompany=jeaxwd
DefaultDirName={autopf}\JeaxMic
DisableProgramGroupPage=yes
DisableDirPage=auto
DisableWelcomePage=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=no
LicenseFile=..\LICENSE
SetupIconFile=jeaxmic.ico
UninstallDisplayIcon={app}\jeaxmic.exe
UninstallDisplayName=JeaxMic
WizardStyle=modern dark
WizardBackColor=#0d1113
WizardImageFile=wizard.png
WizardSmallImageFile=wizard-small.png
WizardSmallImageBackColor=none
ShowLanguageDialog=yes
Compression=lzma2/max
SolidCompression=yes
OutputDir=..\target\setup
OutputBaseFilename=JeaxMic-Setup-{#Version}

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "pl"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "nl"; MessagesFile: "compiler:Languages\Dutch.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[CustomMessages]
en.GetCable=Get VB-Cable, the virtual microphone Discord needs (opens its website)
tr.GetCable=Discord için gereken sanal mikrofonu, VB-Cable'ı indir (sitesi açılır)
de.GetCable=VB-Cable holen, das virtuelle Mikrofon für Discord (öffnet die Website)
es.GetCable=Obtener VB-Cable, el micrófono virtual que necesita Discord (abre su web)
fr.GetCable=Obtenir VB-Cable, le micro virtuel requis pour Discord (ouvre son site)
pt.GetCable=Obter o VB-Cable, o microfone virtual que o Discord precisa (abre o site)
it.GetCable=Scarica VB-Cable, il microfono virtuale per Discord (apre il sito)
pl.GetCable=Pobierz VB-Cable, wirtualny mikrofon dla Discorda (otwiera stronę)
nl.GetCable=VB-Cable ophalen, de virtuele microfoon voor Discord (opent de website)
ru.GetCable=Скачать VB-Cable — виртуальный микрофон для Discord (откроется сайт)
en.InstallCable=Install VB-CABLE, the virtual microphone other apps need (by VB-Audio, www.vb-cable.com; donationware, all participations are welcome)
en.InstallingCable=Installing VB-CABLE. Choose Yes if Windows asks for permission...
tr.InstallCable=Diğer programların kullandığı sanal mikrofonu, VB-CABLE'ı kur (yapımcı: VB-Audio, www.vb-cable.com; bağışla desteklenir, her katkı değerlidir)
tr.InstallingCable=VB-CABLE kuruluyor. Windows izin isterse Evet'i seç...
de.InstallCable=VB-CABLE installieren, das virtuelle Mikrofon für andere Apps (von VB-Audio, www.vb-cable.com; Donationware, jeder Beitrag ist willkommen)
de.InstallingCable=VB-CABLE wird installiert. Wähle Ja, wenn Windows um Erlaubnis fragt...
es.InstallCable=Instalar VB-CABLE, el micrófono virtual que usan otras apps (de VB-Audio, www.vb-cable.com; donationware, toda aportación es bienvenida)
es.InstallingCable=Instalando VB-CABLE. Elige Sí si Windows pide permiso...
fr.InstallCable=Installer VB-CABLE, le micro virtuel requis par les autres apps (par VB-Audio, www.vb-cable.com ; donationware, toute participation est la bienvenue)
fr.InstallingCable=Installation de VB-CABLE. Choisissez Oui si Windows demande l'autorisation...
pt.InstallCable=Instalar o VB-CABLE, o microfone virtual que outros apps usam (de VB-Audio, www.vb-cable.com; donationware, toda contribuição é bem-vinda)
pt.InstallingCable=Instalando o VB-CABLE. Escolha Sim se o Windows pedir permissão...
it.InstallCable=Installa VB-CABLE, il microfono virtuale usato dalle altre app (di VB-Audio, www.vb-cable.com; donationware, ogni contributo è benvenuto)
it.InstallingCable=Installazione di VB-CABLE. Scegli Sì se Windows chiede il permesso...
pl.InstallCable=Zainstaluj VB-CABLE, wirtualny mikrofon dla innych aplikacji (autor: VB-Audio, www.vb-cable.com; donationware, każde wsparcie jest mile widziane)
pl.InstallingCable=Instalowanie VB-CABLE. Wybierz Tak, jeśli Windows poprosi o zgodę...
nl.InstallCable=VB-CABLE installeren, de virtuele microfoon voor andere apps (van VB-Audio, www.vb-cable.com; donationware, elke bijdrage is welkom)
nl.InstallingCable=VB-CABLE wordt geïnstalleerd. Kies Ja als Windows om toestemming vraagt...
ru.InstallCable=Установить VB-CABLE, виртуальный микрофон для других программ (автор: VB-Audio, www.vb-cable.com; donationware, любая поддержка приветствуется)
ru.InstallingCable=Установка VB-CABLE. Выберите «Да», если Windows запросит разрешение...
en.StillOpen=JeaxMic is still open. Save or discard your recording, quit JeaxMic and try again.
tr.StillOpen=JeaxMic hâlâ açık. Kaydını sakla ya da sil, JeaxMic'ten çık ve yeniden dene.
de.StillOpen=JeaxMic ist noch geöffnet. Speichere oder verwirf deine Aufnahme, beende JeaxMic und versuche es erneut.
es.StillOpen=JeaxMic sigue abierto. Guarda o descarta tu grabación, cierra JeaxMic e inténtalo de nuevo.
fr.StillOpen=JeaxMic est encore ouvert. Enregistrez ou supprimez votre prise, quittez JeaxMic et réessayez.
pt.StillOpen=O JeaxMic ainda está aberto. Salve ou descarte sua gravação, feche o JeaxMic e tente de novo.
it.StillOpen=JeaxMic è ancora aperto. Salva o elimina la registrazione, chiudi JeaxMic e riprova.
pl.StillOpen=JeaxMic jest nadal otwarty. Zapisz lub odrzuć nagranie, zamknij JeaxMic i spróbuj ponownie.
nl.StillOpen=JeaxMic is nog open. Bewaar of verwijder je opname, sluit JeaxMic af en probeer het opnieuw.
ru.StillOpen=JeaxMic ещё открыт. Сохраните или удалите запись, закройте JeaxMic и повторите попытку.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"
Name: "vbcable"; Description: "{cm:InstallCable}"; Check: CableMissing

[Files]
Source: "..\target\release\jeaxmic.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion

; The whole package unchanged: VB-Audio allows bundling and silent setup on that
; condition (https://vb-audio.com/Services/licensing.htm), with its origin named.
Source: "..\target\vbcable\*"; Excludes: "VBCABLE_Setup_x64.exe"; DestDir: "{tmp}\vbcable"; Flags: deleteafterinstall; Tasks: vbcable
Source: "..\target\vbcable\VBCABLE_Setup_x64.exe"; DestDir: "{tmp}\vbcable"; Flags: deleteafterinstall; Tasks: vbcable; AfterInstall: InstallCable

[Icons]
Name: "{autoprograms}\JeaxMic"; Filename: "{app}\jeaxmic.exe"
Name: "{autodesktop}\JeaxMic"; Filename: "{app}\jeaxmic.exe"; Tasks: desktopicon

[Registry]
; The app writes this itself when "start with Windows" is on.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "JeaxMic"; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "https://vb-audio.com/Cable/"; Description: "{cm:GetCable}"; Flags: postinstall shellexec nowait skipifsilent; Check: CableMissing
Filename: "{app}\jeaxmic.exe"; Description: "{cm:LaunchProgram,JeaxMic}"; Flags: postinstall nowait skipifsilent

[Code]
var
  CableInstalled: Boolean;

function CableMissing: Boolean;
begin
  Result := not RegKeyExists(HKLM64, 'SYSTEM\CurrentControlSet\Services\VBAudioVACMME');
end;

{ Without it the finish page offers VB-CABLE's website instead. }
procedure InstallCable;
var
  Code: Integer;
begin
  WizardForm.StatusLabel.Caption := CustomMessage('InstallingCable');
  { -i installs, -h hides its window. }
  if not ShellExec('runas', ExpandConstant('{tmp}\vbcable\VBCABLE_Setup_x64.exe'), '-i -h', '',
    SW_HIDE, ewWaitUntilTerminated, Code) then
    Log('VB-CABLE did not start: ' + SysErrorMessage(Code));
  CableInstalled := not CableMissing;
end;

{ VB-Audio asks for a restart to complete the driver. }
function NeedRestart: Boolean;
begin
  Result := CableInstalled;
end;

{ Quits a running JeaxMic the way its own menu does. Ending it by force would
  leave Windows on the virtual microphone. }
function QuitJeaxMic: Boolean;
var
  Code: Integer;
  Exe: String;
begin
  Exe := ExpandConstant('{app}\jeaxmic.exe');
  Result := not FileExists(Exe)
    or (Exec(Exe, '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0));
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  if QuitJeaxMic then
    Result := ''
  else
    Result := CustomMessage('StillOpen');
end;

function InitializeUninstall: Boolean;
begin
  Result := QuitJeaxMic;
  if not Result then
    SuppressibleMsgBox(CustomMessage('StillOpen'), mbError, MB_OK, IDOK);
end;

{ Gives VB-Cable's microphone its own name back. }
procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Code: Integer;
begin
  if Step = usUninstall then
    Exec(ExpandConstant('{app}\jeaxmic.exe'), '--restore-mic-name', '', SW_HIDE, ewWaitUntilTerminated, Code);
end;
