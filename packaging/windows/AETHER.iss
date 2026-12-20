#define AppName "AETHER"
#define AppVersion GetEnv("AETHER_VERSION")
#define AppExeName "aether-browser.exe"
[Setup]
AppId={{AETHER-5F2E7D63-6E12-4F9C-9E4A-3E3B8A3D1F10}
AppName={#AppName}
AppVersion={#AppVersion}
DefaultDirName={autopf}\AETHER
DefaultGroupName=AETHER
OutputDir=..\..\dist
OutputBaseFilename=AETHER-Windows-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupIconFile=..\icons\aether_icon.ico
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
[Files]
Source: "..\..\target\release\{#AppExeName}"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{group}\AETHER"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\AETHER"; Filename: "{app}\{#AppExeName}"
[Run]
Filename: "{app}\{#AppExeName}"; Description: "Launch AETHER"; Flags: nowait postinstall skipifsilent
