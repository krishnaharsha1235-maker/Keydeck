#define MyAppName "KeyDeck"
#define MyAppVersion "1.0.0"
#define MyAppPublisher "KeyDeck"
#define MyAppExeName "keydeck.exe"

[Setup]
AppId={{B4A91A31-9C3E-4A0E-9E42-1D9A3B5E7C11}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\KeyDeck
DefaultGroupName=KeyDeck
OutputDir=..\dist
OutputBaseFilename=KeyDeck-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=admin
UninstallDisplayIcon={app}\{#MyAppExeName}

[Files]
Source: "..\target\release\keydeck.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\KeyDeck"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\KeyDeck"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional icons:"

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch KeyDeck"; Flags: nowait postinstall skipifsilent
