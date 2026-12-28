# Homepage

Launcher desktop pribadi untuk membuka aplikasi dan tool buatan sendiri dari satu tempat, tanpa perlu masuk ke folder tiap project.

**Status:** v0.5.1 (CP5.1, pemeriksaan port server). Berikutnya: CP6 di `docs/ROADMAP-V2.md`. Lihat `CHANGELOG.md`.

## Menjalankan

Pasang alat dulu (`docs/SETUP-WINDOWS.md`), lalu dari folder repo:

```powershell
cargo tauri dev
powershell -ExecutionPolicy Bypass -File scripts\check.ps1
```

## Daftar aplikasi

Salin `config.example.toml` menjadi `config.local.toml`, ubah isinya, lalu periksa:

```powershell
cargo run --manifest-path src-tauri/Cargo.toml --example check_config
```

Jendela menampilkan satu kartu per entri (dikelompokkan menurut `category` bila ada; kolom cari di atas); klik kartu untuk menjalankannya. Entri `server` yang berjalan diberi tanda "Running" dan tombol Stop; klik kartunya lagi hanya membuka URL-nya. Tanpa jendela, satu entri juga bisa dijalankan dari terminal dengan id-nya:

```powershell
cargo run --manifest-path src-tauri/Cargo.toml --example launch_app -- <id>
```

Catatan: di Windows, perintah seperti `npm` sebenarnya `npm.cmd`; tulis nama lengkapnya di `command`.

Lisensi: MIT (`LICENSE`).

## Ringkasan keputusan

- Launcher desktop dengan **Tauri v2 + Rust**. Tampilan HTML/CSS/JS biasa tanpa framework.
- Berdiri sendiri: aplikasi yang diluncurkan tetap di repo dan folder masing-masing. Launcher hanya menyimpan **daftar** (nama, jenis, perintah atau URL, folder kerja).
- Tiga jenis entri: program lokal, URL, dan server lokal + URL.
- Tampilan hanya menerima id, nama, kategori, dan jenis entri, dan hanya mengirim id entri. Rust yang mencari dan menjalankan perintahnya, tanpa shell perantara.
- Sistem operasi target: Windows 11.
- Tingkat penerapan guideline: **Standar** (mulai fase V2).

## Dokumen

| File | Isi |
|---|---|
| `docs/ROADMAP.md` | Acuan tunggal: keputusan terkunci, model ancaman, aturan, daftar CP, pelacak, catatan perubahan |
| `docs/ROADMAP-V2.md` | Fase pasang, rawat, dan keamanan (CP5.1-CP11) |
| `docs/GUIDELINES.md` | Penunjuk ke guideline coding dan Git di repo terpisah |
| `CHANGELOG.md` | Riwayat versi singkat |

## Untuk asisten AI di chat baru

1. Clone repo ini, lalu baca `docs/ROADMAP.md`, `docs/ROADMAP-V2.md`, dan guideline yang ditunjuk `docs/GUIDELINES.md` sebelum menulis apa pun.
2. Kerjakan satu CP per chat. Nyatakan perkiraan ukuran di awal.
3. Kirim hasil lewat branch dan Draft PR dengan `APPLY.md`; patch bila connector tidak bisa dipakai (guideline bagian 4).
4. Jangan pernah meminta kredensial atau token GitHub.
