#Requires -Version 5.1
<#
.SYNOPSIS
  Builds the ReelSet release binary and compiles a Windows .exe installer with Inno Setup 6.
.PARAMETER Offline
  Pass --offline to cargo build (uses locally cached crates only).
.PARAMETER SkipBuild
  Skip cargo build and package the existing target/release binary.
.EXAMPLE
  scripts\build-installer.ps1 -Offline
#>
param(
    [switch]$Offline,
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$cargoText = Get-Content (Join-Path $Root "Cargo.toml") -Raw
$pkgSection = ""
if ($cargoText -match '(?s)\[package\](.*?)(\n\[|\z)') {
    $pkgSection = $Matches[1]
}
if ($pkgSection -match 'version\s*=\s*"([^"]+)"') {
    $AppVersion = $Matches[1]
} else {
    $AppVersion = "0.1.0"
}
Write-Host "Building ReelSet installer for version $AppVersion" -ForegroundColor Cyan

if (-not $SkipBuild) {
    $cargoArgs = @("build", "--release")
    if ($Offline) { $cargoArgs += "--offline" }
    # PowerShell 5.1 converts native stderr into terminating errors when ErrorActionPreference=Stop.
    # Temporarily relax it for cargo and judge success solely by exit code.
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    & cargo @cargoArgs 2>&1 | ForEach-Object { $_.ToString() }
    $cargoExit = $LASTEXITCODE
    $ErrorActionPreference = $prevEap
    if ($cargoExit -ne 0) { throw "cargo build failed with exit code $cargoExit" }
}

$srcExe = Join-Path $Root "target\release\nsh-app-reelset.exe"
if (-not (Test-Path $srcExe)) { throw "Release binary not found: $srcExe" }

$stagingDir = Join-Path $Root "dist\staging"
New-Item -ItemType Directory -Force -Path $stagingDir | Out-Null
$stagedExe = Join-Path $stagingDir "ReelSet.exe"
Copy-Item -Path $srcExe -Destination $stagedExe -Force
Write-Host "Staged executable -> $stagedExe"

$isccCandidates = @()
if ($env:ISCC) { $isccCandidates += $env:ISCC }
if ($env:INNO_SETUP_HOME) { $isccCandidates += (Join-Path $env:INNO_SETUP_HOME "ISCC.exe") }
$isccCandidates += @(
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
)
$cmdIscc = Get-Command "ISCC.exe" -ErrorAction SilentlyContinue
if ($cmdIscc) { $isccCandidates += $cmdIscc.Source }

$iscc = $null
foreach ($c in $isccCandidates) {
    if ($c -and (Test-Path $c)) { $iscc = (Resolve-Path $c).Path; break }
}
if (-not $iscc) {
    throw "Inno Setup 6 not found. Install it with: winget install -e --id JRSoftware.InnoSetup"
}
$innoRoot = Split-Path -Parent $iscc

Write-Host "Using Inno Setup compiler: $iscc (bundled ChineseSimplified.isl)"

$issPath = Join-Path $Root "installer\ReelSet.iss"
$prevEap = $ErrorActionPreference
$ErrorActionPreference = "Continue"
& $iscc "/Qp" "/DAppVersion=$AppVersion" $issPath 2>&1 | ForEach-Object { $_.ToString() }
$isccExit = $LASTEXITCODE
$ErrorActionPreference = $prevEap
if ($isccExit -ne 0) { throw "ISCC.exe failed with exit code $isccExit" }

$outInstaller = Join-Path $Root ("dist\ReelSet-Setup-{0}-x64.exe" -f $AppVersion)
if (-not (Test-Path $outInstaller)) {
    throw "Installer was not produced at expected path: $outInstaller"
}
$sizeMb = [math]::Round((Get-Item $outInstaller).Length / 1MB, 2)
Write-Host ""
Write-Host "Installer built successfully!" -ForegroundColor Green
Write-Host "  Output : $outInstaller"
Write-Host "  Size   : $sizeMb MB"
