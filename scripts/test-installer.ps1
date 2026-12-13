# Refuse to touch an existing installation or unrelated shortcuts.
param([switch]$AllUsers)
$ErrorActionPreference = 'Stop'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{ACD74393-EE88-4BCE-B749-53AC72E8AC83}_is1'
$scope = '/CURRENTUSER'
$programs = 'Programs'
$desktopFolder = 'DesktopDirectory'
$base = "$env:LOCALAPPDATA\Programs"
if ($AllUsers) {
    $scope = '/ALLUSERS'
    $key = $key.Replace('HKCU:', 'HKLM:')
    $programs = 'CommonPrograms'
    $desktopFolder = 'CommonDesktopDirectory'
    $base = $env:ProgramFiles
}
Write-Host "Testing install, upgrade and removal for $scope"
if (Test-Path -LiteralPath $key) { throw 'Existing installation' }
$installer = Get-Item release/*-setup.exe
$version = $installer.VersionInfo.ProductVersion.Trim()
$shortcut = Join-Path ([Environment]::GetFolderPath($programs)) 'Calculator.lnk'
$legacyStart = Join-Path ([Environment]::GetFolderPath($programs)) 'Calculator (Andreas Guther).lnk'
$binary = "$base\aguther\Calculator\calculator.exe"
$desktop = Join-Path ([Environment]::GetFolderPath($desktopFolder)) 'Calculator.lnk'
$legacy = Join-Path ([Environment]::GetFolderPath($desktopFolder)) 'Calculator (Andreas Guther).lnk'
if ((Test-Path $shortcut) -or (Test-Path $legacyStart) -or (Test-Path $desktop) -or (Test-Path $legacy) -or (Test-Path (Split-Path $binary))) {
    throw 'Existing application directory or shortcut'
}
if (@($installer).Count -ne 1) { throw 'Expected one installer' }
function Invoke-SetupProcess($file, $mode = '') {
    $result = Start-Process -FilePath $file -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART $mode" -Wait -PassThru -WindowStyle Hidden
    if ($result.ExitCode -ne 0) { throw "Setup failed with exit code $($result.ExitCode)" }
}
foreach ($file in @('.cache/previous-setup.exe', $installer.FullName)) {
    Invoke-SetupProcess $file "$scope /TASKS=desktopicon"
    $entry = Get-ItemProperty -LiteralPath $key
    if ($entry.DisplayVersion -ne (Get-Item $file).VersionInfo.ProductVersion.Trim()) { throw 'Wrong registered version' }
    if (!(Test-Path $shortcut) -or !(Test-Path $binary)) { throw 'Missing shortcut or executable' }
    if ($entry.DisplayName -ne "Calculator $($entry.DisplayVersion)") { throw 'Incorrect display name' }
    if (!(Test-Path $desktop) -or (Test-Path $legacy)) { throw 'Incorrect desktop shortcut name' }
    if (Test-Path $legacyStart) { throw 'Old Start menu shortcut left behind' }
    foreach ($link in @($shortcut, $desktop)) {
        if ((New-Object -ComObject WScript.Shell).CreateShortcut($link).TargetPath -ne $binary) { throw 'Wrong shortcut target' }
    }
    if ($file -eq '.cache/previous-setup.exe') {
        # Simulate the shortcuts created by version 0.3.1.
        Rename-Item -LiteralPath $shortcut -NewName (Split-Path $legacyStart -Leaf)
        Rename-Item -LiteralPath $desktop -NewName (Split-Path $legacy -Leaf)
    }
}
if ($entry.DisplayVersion -ne $version) { throw 'Upgrade failed' }
if ((Get-FileHash $binary).Hash -ne (Get-FileHash target/release/calculator.exe).Hash) { throw 'Binary mismatch' }
Invoke-SetupProcess (Join-Path (Split-Path $binary) 'unins000.exe')
if ((Test-Path $desktop) -or (Test-Path $legacy)) { throw 'Desktop shortcut left behind' }
if ((Test-Path -LiteralPath $key) -or (Test-Path $shortcut) -or (Test-Path $binary)) { throw 'Incomplete removal' }
