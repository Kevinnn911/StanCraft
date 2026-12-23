# File: scripts/package-portable.ps1
# Builds optimized portable Windows x64 binaries for StanCraft Launcher and BeyondCraft Browser.

param(
    [switch]$StopRunning
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

# Ensure MinGW-w64 binutils (gcc/dlltool) is on PATH when compiling on x86_64-pc-windows-gnu
$MingwCandidates = @(
    "C:\laragon\bin\mingw64\bin",
    "C:\msys64\mingw64\bin",
    "C:\mingw64\bin"
)
foreach ($dir in $MingwCandidates) {
    if ((Test-Path "$dir\dlltool.exe") -and ($env:PATH -notlike "*$dir*")) {
        $env:PATH = "$dir;$env:PATH"
        Write-Host "[StanCraft] Added MinGW toolchain to PATH: $dir"
        break
    }
}

Write-Host "[StanCraft] 1/3 Building frontend production bundles..."
npm run build
if ($LASTEXITCODE -ne 0) { throw "Frontend build failed" }

Write-Host "[StanCraft] 2/3 Building stripped Rust release binaries (embedded custom-protocol UI)..."
cargo build --release -p stancraft --features custom-protocol
if ($LASTEXITCODE -ne 0) { throw "Cargo release build failed for stancraft" }
cargo build --release -p beyondcraft --features custom-protocol
if ($LASTEXITCODE -ne 0) { throw "Cargo release build failed for beyondcraft" }

Write-Host "[StanCraft] 3/3 Assembling portable distribution in dist\..."
$DistDir = Join-Path $Root "dist"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

$RunningProcs = Get-Process -Name "stancraft", "beyondcraft" -ErrorAction SilentlyContinue
if ($RunningProcs) {
    if ($StopRunning) {
        Write-Host "[StanCraft] Stopping running StanCraft/BeyondCraft processes before copying artifacts..."
        $RunningProcs | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 600
    } else {
        $Names = ($RunningProcs | Select-Object -ExpandProperty ProcessName -Unique) -join ", "
        throw "Cannot overwrite dist\ while running: $Names. Close them or re-run with -StopRunning."
    }
}

$ReleaseDir = Join-Path $Root "target\release"
$Artifacts = @("stancraft.exe", "beyondcraft.exe", "WebView2Loader.dll")

foreach ($file in $Artifacts) {
    $src = Join-Path $ReleaseDir $file
    if (-not (Test-Path $src)) {
        if ($file -eq "WebView2Loader.dll") {
            $fallback = Get-ChildItem -Path (Join-Path $ReleaseDir "build") -Recurse -Filter "WebView2Loader.dll" -ErrorAction SilentlyContinue |
                Where-Object { $_.Directory.Name -match "^(x64|amd64)$" } |
                Select-Object -First 1 -ExpandProperty FullName
            if ($fallback) {
                $src = $fallback
            }
        }
    }
    if (-not (Test-Path $src)) {
        throw "Required release artifact missing: $file (searched $ReleaseDir)"
    }
    Copy-Item -Force $src (Join-Path $DistDir $file)
}

$ReadmeText = @"
StanCraft Suite & BeyondCraft Browser (Portable Windows x64)
============================================================

Files in this portable directory:
- stancraft.exe       : StanCraft Suite Launcher (hub for BeyondCraft, Craft Anything, and open-source apps)
- beyondcraft.exe     : BeyondCraft Lightweight Rust Browser (WebView2 + Adblock + CRX3/MV3 + Tab Hibernation)
- WebView2Loader.dll  : Required WebView2 loader library for GNU-compiled binaries

Portable data directory:
- Inside this workspace: stored in ..\.stancraft\ (beside Craft Anything\).
- When copied standalone elsewhere: stored in .\.stancraft\ beside the executables.
- Toggleable anytime to %LOCALAPPDATA%\StanCraft inside StanCraft Settings.
- Launch BeyondCraft profiles via CLI: beyondcraft.exe --profile work
- Launch BeyondCraft Incognito via CLI: beyondcraft.exe --incognito

License: MIT OR Apache-2.0
"@
Set-Content -Path (Join-Path $DistDir "README.txt") -Value $ReadmeText -Encoding UTF8

Write-Host "`n[StanCraft] Portable release artifacts verified:"
foreach ($file in $Artifacts) {
    $p = Join-Path $DistDir $file
    $item = Get-Item $p
    $hash = (Get-FileHash -Algorithm SHA256 $p).Hash.ToLowerInvariant()
    $mb = [math]::Round($item.Length / 1MB, 2)
    Write-Host ("  - {0,-20} {1,6} MB   SHA-256: {2}" -f $file, $mb, $hash)
}
