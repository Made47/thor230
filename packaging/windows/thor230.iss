; Instalator Windows dla Thor 230 (Inno Setup 6.3+ / 7).
;
; Budowanie (robi to GitHub Actions, patrz .github/workflows/build.yml):
;   iscc /DAppVersion=1.1.0 /DArch=x86_64 /DSourceDir=..\..\thor230-windows-x86_64 /O..\.. thor230.iss
;
;   AppVersion - wersja programu (z Cargo.toml)
;   Arch       - x86_64 albo arm64
;   SourceDir  - katalog z thor-gui.exe, thorctl.exe i plikami Qt (po windeployqt)
;   VCRedist   - (opcjonalnie) ścieżka do vc_redist.<arch>.exe; instalator uruchomi go,
;                jeśli w systemie brakuje aktualnego Microsoft Visual C++ Runtime
;
; Domyślnie instalacja dla bieżącego użytkownika (bez uprawnień administratora) do
; %LOCALAPPDATA%\Programs\Thor 230; na pierwszej stronie można wybrać instalację dla wszystkich.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef Arch
  #define Arch "x86_64"
#endif
#ifndef SourceDir
  #define SourceDir "..\..\thor230-windows-" + Arch
#endif

#if Arch == "arm64"
  #define InnoArch "arm64"
  #define VCArch "arm64"
#else
  #define InnoArch "x64compatible"
  #define VCArch "x64"
#endif

#define AppName "Thor 230"
#define AppExe "thor-gui.exe"
#define AppUrl "https://github.com/Made47/thor230"
#define LangDir AddBackslash(CompilerPath) + "Languages\"

[Setup]
; Stały identyfikator - nie zmieniać (po nim Windows rozpoznaje aktualizację tej samej aplikacji).
AppId={{6F2C3A4E-9B1D-4C7A-8E25-23D0A1B7C230}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=Made47
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}/issues
AppUpdatesURL={#AppUrl}/releases
AppComments=Genesis Thor 230 TKL Wireless – RGB lighting
VersionInfoVersion={#AppVersion}
VersionInfoProductName={#AppName}
VersionInfoDescription={#AppName} Setup
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed={#InnoArch}
ArchitecturesInstallIn64BitMode={#InnoArch}
MinVersion=10.0
OutputBaseFilename=thor230-windows-{#Arch}-setup
SetupIconFile=thor230.ico
UninstallDisplayIcon={app}\thor230.ico
UninstallDisplayName={#AppName}
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
ShowLanguageDialog=auto
UsePreviousLanguage=no
CloseApplications=no
ChangesEnvironment=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
[CustomMessages]
english.AutoStart=Start Thor 230 with Windows (in the system tray)
english.AddToPath=Add thorctl (command line) to PATH
english.OtherTasks=Other options:
english.InstallingVC=Installing Microsoft Visual C++ Runtime…

#if FileExists(LangDir + "Polish.isl")
[Languages]
Name: "polish"; MessagesFile: "compiler:Languages\Polish.isl"
[CustomMessages]
polish.AutoStart=Uruchamiaj Thor 230 razem z Windows (w zasobniku)
polish.AddToPath=Dodaj thorctl (wiersz poleceń) do zmiennej PATH
polish.OtherTasks=Inne opcje:
polish.InstallingVC=Instalowanie Microsoft Visual C++ Runtime…
#endif

#if FileExists(LangDir + "Czech.isl")
[Languages]
Name: "czech"; MessagesFile: "compiler:Languages\Czech.isl"
[CustomMessages]
czech.AutoStart=Spouštět Thor 230 s Windows (v oznamovací oblasti)
czech.AddToPath=Přidat thorctl (příkazový řádek) do proměnné PATH
czech.OtherTasks=Další možnosti:
czech.InstallingVC=Instalace Microsoft Visual C++ Runtime…
#endif

#if FileExists(LangDir + "Slovak.isl")
[Languages]
Name: "slovak"; MessagesFile: "compiler:Languages\Slovak.isl"
[CustomMessages]
slovak.AutoStart=Spúšťať Thor 230 s Windows (v oblasti oznámení)
slovak.AddToPath=Pridať thorctl (príkazový riadok) do premennej PATH
slovak.OtherTasks=Ďalšie možnosti:
slovak.InstallingVC=Inštalácia Microsoft Visual C++ Runtime…
#endif

#if FileExists(LangDir + "Ukrainian.isl")
[Languages]
Name: "ukrainian"; MessagesFile: "compiler:Languages\Ukrainian.isl"
[CustomMessages]
ukrainian.AutoStart=Запускати Thor 230 разом із Windows (у системному лотку)
ukrainian.AddToPath=Додати thorctl (командний рядок) до змінної PATH
ukrainian.OtherTasks=Інші параметри:
ukrainian.InstallingVC=Встановлення Microsoft Visual C++ Runtime…
#endif

#if FileExists(LangDir + "Russian.isl")
[Languages]
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
[CustomMessages]
russian.AutoStart=Запускать Thor 230 вместе с Windows (в системном трее)
russian.AddToPath=Добавить thorctl (командная строка) в переменную PATH
russian.OtherTasks=Другие параметры:
russian.InstallingVC=Установка Microsoft Visual C++ Runtime…
#endif

[Languages]
Name: "romanian"; MessagesFile: "lang\Romanian.isl"
[CustomMessages]
romanian.AutoStart=Pornește Thor 230 odată cu Windows (în zona de notificare)
romanian.AddToPath=Adaugă thorctl (linia de comandă) în variabila PATH
romanian.OtherTasks=Alte opțiuni:
romanian.InstallingVC=Se instalează Microsoft Visual C++ Runtime…

#if FileExists(LangDir + "Hungarian.isl")
[Languages]
Name: "hungarian"; MessagesFile: "compiler:Languages\Hungarian.isl"
[CustomMessages]
hungarian.AutoStart=Thor 230 indítása a Windowszal (a tálcán)
hungarian.AddToPath=A thorctl (parancssor) hozzáadása a PATH változóhoz
hungarian.OtherTasks=Egyéb beállítások:
hungarian.InstallingVC=Microsoft Visual C++ Runtime telepítése…
#endif

#if FileExists(LangDir + "Lithuanian.isl")
[Languages]
Name: "lithuanian"; MessagesFile: "compiler:Languages\Lithuanian.isl"
[CustomMessages]
lithuanian.AutoStart=Paleisti Thor 230 kartu su Windows (sistemos dėkle)
lithuanian.AddToPath=Įtraukti thorctl (komandų eilutė) į PATH kintamąjį
lithuanian.OtherTasks=Kitos parinktys:
lithuanian.InstallingVC=Diegiama Microsoft Visual C++ Runtime…
#endif

#if FileExists(LangDir + "Bulgarian.isl")
[Languages]
Name: "bulgarian"; MessagesFile: "compiler:Languages\Bulgarian.isl"
[CustomMessages]
bulgarian.AutoStart=Стартирай Thor 230 заедно с Windows (в системната лента)
bulgarian.AddToPath=Добави thorctl (команден ред) към променливата PATH
bulgarian.OtherTasks=Други опции:
bulgarian.InstallingVC=Инсталиране на Microsoft Visual C++ Runtime…
#endif

#if FileExists(LangDir + "Dutch.isl")
[Languages]
Name: "dutch"; MessagesFile: "compiler:Languages\Dutch.isl"
[CustomMessages]
dutch.AutoStart=Thor 230 starten met Windows (in het systeemvak)
dutch.AddToPath=thorctl (opdrachtregel) toevoegen aan PATH
dutch.OtherTasks=Overige opties:
dutch.InstallingVC=Microsoft Visual C++ Runtime installeren…
#endif

#if FileExists(LangDir + "Portuguese.isl")
[Languages]
Name: "portuguese"; MessagesFile: "compiler:Languages\Portuguese.isl"
[CustomMessages]
portuguese.AutoStart=Iniciar o Thor 230 com o Windows (na área de notificação)
portuguese.AddToPath=Adicionar o thorctl (linha de comandos) ao PATH
portuguese.OtherTasks=Outras opções:
portuguese.InstallingVC=A instalar o Microsoft Visual C++ Runtime…
#endif

#if FileExists(LangDir + "German.isl")
[Languages]
Name: "german"; MessagesFile: "compiler:Languages\German.isl"
[CustomMessages]
german.AutoStart=Thor 230 mit Windows starten (im Infobereich)
german.AddToPath=thorctl (Befehlszeile) zu PATH hinzufügen
german.OtherTasks=Weitere Optionen:
german.InstallingVC=Microsoft Visual C++ Runtime wird installiert…
#endif

#if FileExists(LangDir + "French.isl")
[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
[CustomMessages]
french.AutoStart=Démarrer Thor 230 avec Windows (dans la zone de notification)
french.AddToPath=Ajouter thorctl (ligne de commande) au PATH
french.OtherTasks=Autres options :
french.InstallingVC=Installation de Microsoft Visual C++ Runtime…
#endif

#if FileExists(LangDir + "Spanish.isl")
[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
[CustomMessages]
spanish.AutoStart=Iniciar Thor 230 con Windows (en la bandeja del sistema)
spanish.AddToPath=Añadir thorctl (línea de comandos) al PATH
spanish.OtherTasks=Otras opciones:
spanish.InstallingVC=Instalando Microsoft Visual C++ Runtime…
#endif

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "autostart"; Description: "{cm:AutoStart}"; GroupDescription: "{cm:OtherTasks}"; Flags: unchecked
Name: "addtopath"; Description: "{cm:AddToPath}"; GroupDescription: "{cm:OtherTasks}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "thor230.ico"; DestDir: "{app}"; Flags: ignoreversion
#ifdef VCRedist
Source: "{#VCRedist}"; DestDir: "{tmp}"; DestName: "vc_redist.exe"; Flags: deleteafterinstall; Check: VCRedistNeeded
#endif

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; IconFilename: "{app}\thor230.ico"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; IconFilename: "{app}\thor230.ico"; Tasks: desktopicon

[Registry]
; Ten sam wpis, który zakłada program (Ustawienia → Uruchamiaj razem z systemem).
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Thor230"; ValueData: """{app}\{#AppExe}"" --minimized"; Tasks: autostart; Flags: uninsdeletevalue

[Run]
#ifdef VCRedist
Filename: "{tmp}\vc_redist.exe"; Parameters: "/install /passive /norestart"; StatusMsg: "{cm:InstallingVC}"; Flags: shellexec waituntilterminated; Verb: "runas"; Check: VCRedistNeeded
#endif
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/f /im {#AppExe}"; Flags: runhidden; RunOnceId: "StopThorGui"

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';

{ Microsoft Visual C++ 2015-2022 Runtime: Qt 6.8 wymaga wersji 14.40 lub nowszej. }
function VCRedistNeeded: Boolean;
var
  Installed, Major, Minor: Cardinal;
  Key: String;
begin
  Key := 'SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\{#VCArch}';
  Result := True;
  if RegQueryDWordValue(HKLM64, Key, 'Installed', Installed) and (Installed = 1) and
     RegQueryDWordValue(HKLM64, Key, 'Major', Major) and
     RegQueryDWordValue(HKLM64, Key, 'Minor', Minor) then
    Result := (Major < 14) or ((Major = 14) and (Minor < 40));
end;

{ Zmienna PATH: dla bieżącego użytkownika albo (instalacja dla wszystkich) systemowa. }
procedure PathRoot(var Root: Integer; var Key: String);
begin
  if IsAdminInstallMode then
  begin
    Root := HKLM;
    Key := 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment';
  end
  else
  begin
    Root := HKCU;
    Key := 'Environment';
  end;
end;

function PathContains(const Paths, Dir: String): Boolean;
begin
  Result := Pos(';' + Uppercase(Dir) + ';', ';' + Uppercase(Paths) + ';') > 0;
end;

procedure AddToPath(const Dir: String);
var
  Root: Integer;
  Key, Paths: String;
begin
  PathRoot(Root, Key);
  if not RegQueryStringValue(Root, Key, 'Path', Paths) then
    Paths := '';
  if PathContains(Paths, Dir) then
    Exit;
  if (Paths <> '') and (Copy(Paths, Length(Paths), 1) <> ';') then
    Paths := Paths + ';';
  RegWriteExpandStringValue(Root, Key, 'Path', Paths + Dir);
end;

procedure RemoveFromPath(const Dir: String);
var
  Root: Integer;
  Key, Paths: String;
  P: Integer;
begin
  PathRoot(Root, Key);
  if not RegQueryStringValue(Root, Key, 'Path', Paths) then
    Exit;
  Paths := ';' + Paths + ';';
  P := Pos(';' + Uppercase(Dir) + ';', Uppercase(Paths));
  if P = 0 then
    Exit;
  Delete(Paths, P, Length(Dir) + 1);
  { usuń dodane średniki z początku i końca }
  Paths := Copy(Paths, 2, Length(Paths) - 2);
  RegWriteExpandStringValue(Root, Key, 'Path', Paths);
end;

{ Przed instalacją/aktualizacją zamknij działający program (zwykle siedzi w zasobniku). }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/f /im {#AppExe}', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Result := '';
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
    AddToPath(ExpandConstant('{app}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    RemoveFromPath(ExpandConstant('{app}'));
    { wpis autostartu mógł założyć sam program }
    RegDeleteValue(HKCU, RunKey, 'Thor230');
  end;
end;
