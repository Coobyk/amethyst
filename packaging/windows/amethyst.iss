; Inno Setup script for the Amethyst Windows installer.
; Build with: iscc packaging\windows\amethyst.iss
#define MyAppName "Amethyst"
#define MyAppVersion "0.1.0"
#define MyAppExeName "amethyst.exe"

[Setup]
AppId={{7C0A2B8E-2F5A-4E9B-9E4D-2A6C1F0C4B21}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher=Amethyst
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
OutputDir=..\..\dist
OutputBaseFilename=amethyst-windows-x86_64-setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional icons:"; Flags: unchecked

[Files]
Source: "..\..\amethyst.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\assets\fonts\*"; DestDir: "{app}\assets\fonts"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName}"; Flags: nowait postinstall skipifsilent
