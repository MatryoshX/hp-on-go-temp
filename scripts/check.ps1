# Runs format, lint, tests and the version check. Usage (from the repo root):
#   powershell -ExecutionPolicy Bypass -File scripts\check.ps1
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
$manifest = Join-Path $root 'src-tauri/Cargo.toml'
$script:failed = $false

function Report($ok, $name) {
    if ($ok) { Write-Host "[OK]    $name" }
    else { Write-Host "[GAGAL] $name"; $script:failed = $true }
}

cargo fmt --manifest-path $manifest --check
Report ($LASTEXITCODE -eq 0) 'format'
cargo clippy --manifest-path $manifest --locked --all-targets -- -D warnings
Report ($LASTEXITCODE -eq 0) 'lint'
cargo test --manifest-path $manifest --locked
Report ($LASTEXITCODE -eq 0) 'tes'

$cargo = [regex]::Match((Get-Content $manifest -Raw), '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
$tauri = (Get-Content (Join-Path $root 'src-tauri/tauri.conf.json') -Raw | ConvertFrom-Json).version
$log = [regex]::Match((Get-Content (Join-Path $root 'CHANGELOG.md') -Raw), '(?m)^## (\d+\.\d+\.\d+)').Groups[1].Value
Report ($cargo -and $cargo -eq $tauri -and $cargo -eq $log) "versi sama: Cargo=$cargo, Tauri=$tauri, CHANGELOG=$log"

if ($script:failed) { exit 1 }
