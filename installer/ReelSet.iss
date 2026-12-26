; ReelSet Windows Installer Script (Inno Setup 6)
; Normally built via scripts/build-installer.ps1 which passes /DAppVersion and /DHaveCn.

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef AppGitHubUrl
  #define AppGitHubUrl "https://github.com/qyjhaizaishangke/ReelSet"
#endif

[Setup]
AppId={{5B8C3D2A-7F1E-4A6B-9C0D-2E3F4A5B6C7D}
AppName=ReelSet
AppVersion={#AppVersion}
AppVerName=ReelSet {#AppVersion}
AppPublisher=ReelSet Contributors
AppPublisherURL={#AppGitHubUrl}
AppSupportURL={#AppGitHubUrl}/issues
AppUpdatesURL={#AppGitHubUrl}/releases
DefaultDirName={localappdata}\Programs\ReelSet
DefaultGroupName=ReelSet
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=ReelSet-Setup-{#AppVersion}-x64
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\ReelSet.exe,0
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
WizardSizePercent=110
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
CloseApplications=yes
RestartApplications=no
AllowNoIcons=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "chinesesimplified"; MessagesFile: "ChineseSimplified.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\dist\staging\ReelSet.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\ReelSet"; Filename: "{app}\ReelSet.exe"; IconFilename: "{app}\ReelSet.exe"; IconIndex: 0
Name: "{autodesktop}\ReelSet"; Filename: "{app}\ReelSet.exe"; IconFilename: "{app}\ReelSet.exe"; IconIndex: 0; Tasks: desktopicon

[Run]
Filename: "{app}\ReelSet.exe"; Description: "{cm:LaunchProgram,ReelSet}"; Flags: nowait postinstall skipifsilent
