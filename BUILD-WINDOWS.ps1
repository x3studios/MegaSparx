$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$Tauri = Join-Path $Root 'src-tauri'

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'Rust/Cargo is not installed. Install Rust stable with the MSVC target first.'
}

cargo install tauri-cli --version '^2' --locked
if ($LASTEXITCODE -ne 0) { throw 'Could not install the Tauri CLI.' }
Push-Location $Tauri
try {
    cargo tauri build --bundles nsis,msi
    if ($LASTEXITCODE -ne 0) { throw 'Tauri build failed. Read the Cargo/Tauri errors above.' }
}
finally {
    Pop-Location
}
Write-Host 'Build complete. Installers are in src-tauri\target\release\bundle\.'
