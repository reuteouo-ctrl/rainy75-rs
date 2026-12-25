$ErrorActionPreference = "Stop"

$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if (Test-Path $cargoBin) {
    $env:PATH = "$cargoBin;$env:PATH"
}

# Avoid GNU ld non-ASCII path failures if the repo lives under a Chinese/non-ASCII folder.
$hasNonAscii = $PSScriptRoot -match '[^\x00-\x7F]'
if ($hasNonAscii -and -not $env:CARGO_TARGET_DIR) {
    $env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "rainy75-rs-target"
}
$targetRoot = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $PSScriptRoot "target" }

$activeHost = (& rustc -vV | Select-String '^host:').ToString().Split(' ')[1].Trim()
Write-Host "Detected Rust host: $activeHost" -ForegroundColor Cyan
Write-Host "Cargo target dir  : $targetRoot" -ForegroundColor Cyan

Push-Location $PSScriptRoot
try {
    # 1. Run core unit + fuzz/robustness tests
    $env:RUSTFLAGS = ""
    cargo test -p rainy75-core

    # 2. Build release binaries (MSVC/gnullvm native OR legacy windows-gnu + rust-lld fallback)
    if ($activeHost -like "*msvc*" -or $activeHost -like "*gnullvm*") {
        cargo build --release --workspace
        $outDir = Join-Path $targetRoot "release"
    } else {
        $toolchainDir = Join-Path $env:USERPROFILE ".rustup\toolchains\stable-x86_64-pc-windows-gnu"
        $lld = Join-Path $toolchainDir "lib\rustlib\x86_64-pc-windows-gnu\bin\rust-lld.exe"
        if (-not (Test-Path $lld)) {
            throw "rust-lld.exe not found at $lld. Install MSVC/gnullvm toolchain or x86_64-pc-windows-gnu target."
        }

        $stubDir = Join-Path $targetRoot "win-stubs"
        New-Item -ItemType Directory -Force -Path $stubDir | Out-Null
        $libs = @(
            "shell32","gdi32","advapi32","ole32","opengl32","cfgmgr32",
            "d2d1","d3d12","d3dcompiler","dcomp","dwrite","dxgi",
            "msimg32","oleaut32","windowscodecs","winspool"
        )
        foreach ($l in $libs) {
            $dst = Join-Path $stubDir "lib$l.a"
            if (-not (Test-Path $dst)) {
                [System.IO.File]::WriteAllBytes($dst, [System.Text.Encoding]::ASCII.GetBytes("!<arch>`n"))
            }
        }

        $env:RUSTFLAGS = "-C link-self-contained=yes -C linker-flavor=ld.lld -C linker=$lld -L native=$stubDir"
        cargo build --release --target x86_64-pc-windows-gnullvm -p rainy75-core
        cargo build --release --target x86_64-pc-windows-gnullvm -p rainy75-gui
        $outDir = Join-Path $targetRoot "x86_64-pc-windows-gnullvm\release"
    }

    $dist = Join-Path $PSScriptRoot "dist"
    New-Item -ItemType Directory -Force -Path $dist | Out-Null
    Copy-Item (Join-Path $outDir "rainy75-gui.exe") (Join-Path $dist "Rainy75-RS.exe") -Force
    Copy-Item (Join-Path $outDir "rainy75-probe.exe") (Join-Path $dist "rainy75-probe.exe") -Force

    Write-Host "`n=== Build Complete ===" -ForegroundColor Green
    Get-Item (Join-Path $dist "*.exe") | Select-Object Name, @{N="SizeMB";E={[math]::Round($_.Length/1MB, 2)}}, FullName | Format-Table -AutoSize
} finally {
    Pop-Location
}
