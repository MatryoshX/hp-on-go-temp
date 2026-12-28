# CP5.1 - a server entry is not started when its port is already taken.
# Usage (from the repo root):
#   powershell -ExecutionPolicy Bypass -File scripts\verify-cp5-1.ps1
# Part 1 is automatic. Part 2 is manual: this script holds the port itself and you click
# the card. It changes no file. Add the test entry from APPLY.md before running it.
$ErrorActionPreference = 'Continue'
. "$PSScriptRoot\common.ps1"
Set-Location (Split-Path -Parent $PSScriptRoot)
$port = 8765

Write-Host '== Bagian 1: otomatis =='
# A separate process, because check.ps1 ends with 'exit'.
$shell = (Get-Process -Id $PID).Path
& $shell -NoProfile -ExecutionPolicy Bypass -File "$PSScriptRoot\check.ps1"
Report ($LASTEXITCODE -eq 0) 'check.ps1 (format, lint, tes, versi sama)'
$version = [regex]::Match((Get-Content 'src-tauri/Cargo.toml' -Raw), '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
Report ([version]$version -ge [version]'0.5.1') "versi $version minimal 0.5.1"

Write-Host ''
Write-Host '== Bagian 2: manual =='
$listener = New-Object System.Net.Sockets.TcpListener([System.Net.IPAddress]::Loopback, $port)
try { $listener.Start() }
catch {
    Report $false "port $port tidak bisa dipakai untuk uji; tutup program yang memakainya"
    Write-Record
    exit 1
}
try {
    Step 'A1' @(
        "Skrip ini sekarang memegang port $port (berperan sebagai program lain).",
        "Buka jendela terminal kedua di folder repo, jalankan 'cargo tauri dev',",
        "lalu klik kartu 'CP5.1 test'.",
        "Harapan: kartu menampilkan 'port $port is already in use ...';",
        'tidak ada jendela konsol server dan browser tidak terbuka.'
    )
}
finally { $listener.Stop() }

Step 'A2' @(
    "Port sudah dilepas. Klik kartu 'CP5.1 test' lagi.",
    'Harapan: konsol server muncul, browser membuka daftar file, kartu bertanda Running.'
)
Step 'A3' @(
    'Klik kartu yang sama sekali lagi (server masih Running).',
    'Harapan: hanya browser membuka halaman lagi; tanpa error dan tanpa konsol kedua.'
)
Step 'A4' @(
    'Klik Stop, tunggu tanda Running hilang, lalu klik kartunya lagi.',
    'Harapan: server mulai lagi tanpa error port.'
)
Step 'A5' @(
    'Biarkan server Running. Tutup jendela Homepage (konsol server tetap terbuka).',
    "Jalankan 'cargo tauri dev' lagi, lalu klik kartu 'CP5.1 test'.",
    'Harapan: error port sudah dipakai (perilaku baru, disengaja).',
    'Setelah itu tutup konsol server secara manual.'
)

Write-Record
if ($script:failures -gt 0) { exit 1 }
