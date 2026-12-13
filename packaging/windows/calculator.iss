#define Product "Calculator"
#define Publisher "Andreas Guther"
#define Website "https://github.com/aguther/calculator"
#ifndef Version
  #error Supply /DVersion=x.y.z
#endif

[Setup]
AppId={{ACD74393-EE88-4BCE-B749-53AC72E8AC83}
AppName={#Product}
AppVersion={#Version}
AppVerName={#Product} {#Version}
AppPublisher={#Publisher}
AppPublisherURL={#Website}
AppSupportURL={#Website}/issues
AppUpdatesURL={#Website}/releases/latest
VersionInfoVersion={#Version}.0
VersionInfoProductName={#Product}
VersionInfoCompany={#Publisher}
VersionInfoDescription={#Product} {#Version} Setup
DefaultDirName={autopf}\aguther\Calculator
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
UsePreviousPrivileges=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
DisableProgramGroupPage=yes
DisableDirPage=auto
WizardStyle=modern
SetupIconFile=..\..\assets\windows\calculator.ico
UninstallDisplayIcon={app}\calculator.exe
UninstallDisplayName={#Product} {#Version}
OutputDir=..\..\release
OutputBaseFilename=calculator-{#Version}-windows-x64-setup
Compression=lzma2
SolidCompression=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "..\..\target\release\calculator.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\.cache\THIRD_PARTY_LICENSES.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\docs\desktop.md"; DestDir: "{app}"; DestName: "README.md"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Calculator (Andreas Guther)"; Filename: "{app}\calculator.exe"
Name: "{autodesktop}\Calculator (Andreas Guther)"; Filename: "{app}\calculator.exe"; Tasks: desktopicon
