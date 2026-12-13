# Compile the production installer and a synthetic prior version for hosted CI.
param([string]$Compiler = 'ISCC.exe', [switch]$TestUpgrade)
$ErrorActionPreference = 'Stop'
$version = python -c "import tomllib; print(tomllib.load(open('Cargo.toml','rb'))['workspace']['package']['version'])"
if ($LASTEXITCODE -ne 0 -or $version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid version' }
& $Compiler /Q "/DVersion=$version" packaging/windows/calculator.iss
if ($LASTEXITCODE -ne 0) { throw 'Installer compilation failed' }
if ($TestUpgrade) {
    & $Compiler /Q /DVersion=0.0.0 "/O$PWD\.cache" /Fprevious-setup packaging/windows/calculator.iss
    if ($LASTEXITCODE -ne 0) { throw 'Fixture compilation failed' }
    & "$PSScriptRoot/test-installer.ps1"
}
