# Shared helpers for the verify scripts. Dot-source it: . "$PSScriptRoot\common.ps1"
$script:failures = 0

function Report($ok, $name) {
    if ($ok) { Write-Host "[OK]    $name" }
    else { Write-Host "[GAGAL] $name"; $script:failures++ }
}

# Title of a manual step, its instructions, then a pause.
function Step($title, $lines) {
    Write-Host ''
    Write-Host "== $title =="
    foreach ($line in $lines) { Write-Host "  $line" }
    [void](Read-Host '  Tekan Enter untuk lanjut')
}

function Write-Record {
    Write-Host ''
    if ($script:failures -eq 0) { Write-Host 'Bagian otomatis: semua [OK].' }
    else { Write-Host "Bagian otomatis: $($script:failures) [GAGAL]." }
    Write-Host 'Laporkan juga hasil langkah manual per label.'
}
