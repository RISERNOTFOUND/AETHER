$ErrorActionPreference = 'Stop'

Write-Host "AETHER setup" -ForegroundColor Cyan
Write-Host "This installs Rust if needed, downloads dependencies, and builds AETHER."

function Find-Command([string]$Name) {
    return Get-Command $Name -ErrorAction SilentlyContinue
}

if (-not (Find-Command 'cargo')) {
    if (-not (Find-Command 'rustup')) {
        if (-not (Find-Command 'winget')) {
            throw "Rust is not installed and winget is unavailable. Install Rust from https://rustup.rs and run this script again."
        }
        Write-Host "Installing Rust through rustup..." -ForegroundColor Yellow
        winget install --id Rustlang.Rustup --exact --accept-source-agreements --accept-package-agreements
        Write-Host "Rust was installed. Open a new PowerShell window and run this script again." -ForegroundColor Green
        exit 0
    }
    rustup default stable
}

$cargo = Find-Command 'cargo'
if (-not $cargo) {
    throw "Cargo is not available in this PowerShell session. Close and reopen PowerShell, then run setup-aether.ps1 again."
}

Write-Host "Rust: $(& cargo --version)" -ForegroundColor DarkGray
Write-Host "Building AETHER in release mode..." -ForegroundColor Yellow
cargo build --release

$exe = Join-Path $PSScriptRoot 'target\release\aether-browser.exe'
if (-not (Test-Path $exe)) {
    throw "The build completed without producing $exe"
}

Write-Host "AETHER built successfully:" -ForegroundColor Green
Write-Host $exe
$answer = Read-Host "Launch AETHER now? (Y/N)"
if ($answer -match '^[Yy]$') {
    Start-Process -FilePath $exe -WorkingDirectory $PSScriptRoot
}
