# ROADMAP - Homepage (launcher desktop)

Dibuat 2026-12-14. Tingkat penerapan guideline: **Ringan** (lihat `docs/GUIDELINES.md` bagian 1). Dokumen ini dibaca pemilik dan asisten AI di awal setiap sesi.

## 1. Ringkasan

Launcher desktop pribadi untuk menjalankan aplikasi dan tool buatan sendiri (Python, Rust, Dart/Flutter) dari satu jendela, supaya tidak perlu membuka folder tiap project. Aplikasi yang diluncurkan tetap mandiri; launcher hanya menyimpan daftarnya.

## 2. Konteks pemilik

- Bukan programmer profesional. Bahasa yang pernah dipakai: Python (paling sering), Rust (terbaru), Dart + Flutter (sebelumnya).
- Windows 11. Aplikasi yang dibuat umumnya offline dan hanya dipakai sendiri; kelak mungkin ada yang hybrid atau online.
- Istilah teknis dijelaskan dengan bahasa awam, dengan bagian "konsep yang muncul" per CP.

## 3. Keputusan terkunci

| Hal | Keputusan |
|---|---|
| Bentuk | Aplikasi desktop (bukan web), karena halaman web tidak boleh menjalankan program lokal |
| Kerangka | Tauri v2 + Rust |
| Tampilan | HTML/CSS/JS biasa, tanpa framework, tanpa `innerHTML` |
| OS target | Windows 11 |
| Struktur | Launcher berdiri sendiri; tidak ada kode aplikasi lain di repo ini |
| Jenis entri | `program` (jalankan perintah dari folder kerja), `url` (buka di browser), `server` (jalankan server lokal, lalu buka URL-nya) |
| Cara menjalankan | Tanpa shell perantara; perintah dan argumen dipisah |
| Pemicu dari tampilan | Hanya id entri; Rust mencari perintahnya di konfigurasi |
| Membuka URL | Memanggil `explorer.exe` langsung dengan URL sebagai satu-satunya argumen (tanpa shell, tanpa dependensi baru; diputuskan pemilik 2026-12-18) |
| Jendela konsol (Windows) | Entri `program` tanpa jendela konsol; entri `server` dengan konsol terlihat (diputuskan pemilik 2026-12-18) |
| Entri `server` | Menunggu port menjawab (maksimal 15 detik) sebelum URL dibuka; hanya `localhost` dan alamat loopback yang diperiksa (diputuskan pemilik 2026-12-18) |
| Bahasa | Default guideline bagian 10: kode, komentar, teks program Inggris; dokumen `.md` Indonesia |
| Repo | `MatryoshX/hp-on-go-temp`, publik |
| Lisensi | MIT |
| Node.js | Tidak dipakai; Tauri CLI dipasang lewat Cargo (disetujui pemilik 2026-12-17: tanpa Node.js untuk sementara, dipakai bila pengembangan membutuhkannya) |
| Konfigurasi | TOML, `config.local.toml` di akar repo (diabaikan git); contoh di `config.example.toml` |
| Tingkat | Ringan; commit langsung ke `main`; tag `vX.Y.Z` beranotasi untuk rilis |
| Alat Rust | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `Cargo.lock` terkunci |
| Skrip check | `scripts/check.ps1` (target hanya Windows); ASCII saja (guideline bagian 12) |
| Dependensi | Sesedikit mungkin; tiap tambahan butuh alasan tertulis dan persetujuan pemilik |

### Keputusan yang masih terbuka

| Hal | Diputuskan di |
|---|---|
| Apakah CP5 dipecah | Awal CP5, menurut ukuran |

## 4. Model ancaman (jujur)

**Dilindungi:**
- Tampilan tidak bisa menjalankan perintah sembarang; hanya id entri yang ada di daftar.
- Nama atau teks di konfigurasi tidak bisa menyisipkan kode ke tampilan (`textContent`, CSP ketat).
- Karakter khusus di argumen tidak berubah menjadi perintah lain (tanpa shell).
- Tidak ada koneksi keluar dari launcher itu sendiri, tidak ada telemetri, tidak ada CDN. Menunggu server hanya mencoba `localhost` dan alamat loopback; untuk host lain URL dibuka tanpa menunggu.
- Pesan error tidak memuat argumen perintah maupun URL (bisa berisi token).

**TIDAK dilindungi:**
- Siapa pun atau program apa pun yang bisa mengedit file konfigurasi bisa membuat launcher menjalankan program apa pun. Perlindungannya adalah izin file Windows, bukan fitur launcher.
- Program yang diluncurkan berjalan dengan hak akses penggunamu, tanpa sandbox.
- Komputer yang sudah terinfeksi.
- Aplikasi yang diluncurkan: keamanannya tanggung jawab project masing-masing.

## 5. Aturan keamanan yang tidak boleh dilanggar

1. Tampilan tidak pernah mengirim perintah mentah, hanya id entri.
2. Tidak ada `innerHTML`; hanya `textContent` dan DOM.
3. CSP ketat tanpa sumber eksternal; semua aset ikut dikemas.
4. Capabilities Tauri minimal: hanya perintah yang benar-benar dipakai yang diizinkan.
5. Tanpa shell perantara saat menjalankan program. URL yang dibuka hanya `http` atau `https`.
6. Rahasia (token, password) tidak masuk git, log, pesan error, atau argumen perintah. Asisten tidak pernah meminta kredensial asli.
7. Tidak membuat algoritma kripto sendiri (saat ini tidak ada kebutuhan kripto).
8. Format konfigurasi berversi; versi yang lebih baru dari yang dikenal ditolak.
9. Perubahan aturan ini hanya dengan alasan dan risiko tertulis serta persetujuan eksplisit pemilik.

## 6. Struktur target

```
homepage/
  README.md  CHANGELOG.md  .gitignore  .gitattributes
  docs/            ROADMAP.md  GUIDELINES.md
  scripts/         check.ps1
  src/             tampilan (HTML, CSS, JS)
  src-tauri/       kode Rust (pustaka terpisah dari pintu masuk), tauri.conf.json, capabilities
  .github/workflows/ci.yml
```

Pustaka dan pintu masuk dipisah (`lib.rs` + `main.rs`) supaya logika bisa dites. Logika konfigurasi dan peluncuran tidak tahu apa pun tentang Tauri atau tampilan.

## 7. Daftar CP

Ukuran = perkiraan baris efektif di luar tes, dokumen, skrip, dan data. Dinyatakan ulang di awal tiap CP. Di atas sekitar 600 baris dipecah (tiap bagian tidak di bawah sekitar 250).

### CP1 - Kerangka project dan jendela kosong (v0.1.0, sekitar 150 baris)
- Isi: prasyarat Windows 11 (Rust MSVC, Microsoft C++ Build Tools, WebView2), proyek Tauri v2 kosong, CSP ketat, capabilities minimal, `scripts/check.ps1`, `ci.yml`, README dan CHANGELOG diperbarui.
- Dependensi baru: Tauri dan turunannya; alasan dan daftar dicatat.
- Konsep yang muncul: Tauri (jendela + WebView2), Cargo workspace, CSP, capabilities.
- Selesai bila:
  - `cargo tauri dev` (atau padanannya) membuka jendela kosong di Windows 11.
  - `scripts/check.ps1` lulus: fmt, clippy `-D warnings`, tes, versi di `Cargo.toml` = `tauri.conf.json` = `CHANGELOG.md`.
  - Tes memastikan CSP tidak mengizinkan sumber eksternal.
  - Keputusan Node.js (perlu atau tidak) tercatat di catatan perubahan.

### CP2 - Konfigurasi berversi (v0.2.0, sekitar 200 baris)
- Isi: format file daftar aplikasi (versi di header), pembaca dan validator, lokasi file, contoh konfigurasi.
- Dependensi baru: mungkin satu pustaka parser (sesuai format yang dipilih); persetujuan dulu.
- Selesai bila (tes unit):
  - File valid terbaca; id duplikat ditolak; jenis tidak dikenal ditolak.
  - Versi lebih baru dari yang dikenal ditolak; file kosong, rusak, atau terpotong tidak membuat crash.
  - Nama dengan Unicode dan path dengan spasi diterima.

### CP3 - Menjalankan program dan membuka URL (v0.3.0, sekitar 200 baris)
- Isi: peluncuran berdasarkan id, tanpa shell, dari folder kerja entri; pembukaan URL `http`/`https`; jenis `server` (jalankan lalu buka URL).
- Dependensi baru: tidak ada (diputuskan: `explorer.exe`, bukan plugin).
- Selesai bila:
  - Id yang tidak ada ditolak; URL selain `http`/`https` ditolak.
  - Argumen berisi karakter khusus (`&`, `|`, spasi) sampai ke program apa adanya (tes dengan program uji).
  - Pesan error jelas dan tidak berisi rahasia.
  - Manual: satu tool Python dan satu tool Rust milikmu terbuka dari folder aslinya (dijalankan lewat `examples/launch_app.rs`, karena tampilan baru memakai perintahnya di CP4).

### CP4 - Tampilan kartu (v0.4.0, sekitar 250 baris)
- Isi: daftar kartu dari konfigurasi, tombol terhubung ke perintah Rust, tampilan error.
- Dependensi baru: tidak ada.
- Selesai bila:
  - Tidak ada `innerHTML` di berkas JS (tes pemindai); tidak ada sumber eksternal.
  - Atribut `hidden` benar-benar menyembunyikan elemen (tes).
  - Kontras warna minimal 4,5:1, dihitung dari token CSS (tes).
  - Manual: klik kartu menjalankan aplikasi yang benar.

### CP5 - Poles (v0.5.0, sekitar 250 baris, dapat dipecah)
- Isi: ikon, kategori, pencarian, status server lokal, tombol berhenti untuk entri `server`.
- Selesai bila: ditentukan di awal CP5 setelah CP4 selesai (CP yang belum dikerjakan boleh berubah atas keputusan pemilik, dicatat).

## 8. Di luar cakupan

Telemetri, pembaruan otomatis, sinkronisasi cloud, akun atau login, menjalankan lewat shell, editor konfigurasi di dalam aplikasi, installer dan CD. Bila diperlukan nanti, jadi CP baru lewat keputusan pemilik.

## 9. Aturan konsistensi, format paket, aturan asisten

Berlaku apa adanya dari `docs/GUIDELINES.md`: bagian 3 (workflow CP, penomoran, ukuran), bagian 4 (paket dan `APPLY.md`), bagian 5 (Git), bagian 6 (verifikasi dan laporan jujur), bagian 11 (aturan asisten). Penyimpangan dicatat di bagian 11 dokumen ini.

## 10. Pelacak status

| CP | Status | Tag git | Tanggal |
|---|---|---|---|
| Dokumen awal | Selesai | (tanpa tag, commit non-CP) | - |
| CP1 | Selesai (diverifikasi pemilik di Windows 11) | v0.1.0 | 2026-12-17 |
| CP2 | Selesai (diverifikasi pemilik di Windows 11) | v0.2.0 | 2026-12-18 |
| CP3 | Menunggu verifikasi pemilik | - | - |
| CP4 | Belum dikerjakan | - | - |
| CP5 | Belum dikerjakan | - | - |

## 11. Penyimpangan dari guideline

Belum ada.

## 12. Catatan perubahan

- 2026-12-14, dokumen awal: dibuat dari sesi brainstorming. Keputusan: desktop (bukan web) karena halaman web tidak boleh menjalankan program lokal; Tauri v2 + Rust atas pilihan pemilik; tampilan tanpa framework untuk menekan dependensi; bahasa kode dan dokumen memakai default (Avatar Generator akan disamakan kemudian, atas keterangan pemilik); tingkat Ringan. Ukuran tiap CP adalah perkiraan awal, belum diukur. Belum ada kode, sehingga belum ada yang diuji.
- 2026-12-16, CP1 (v0.1.0): (1) Lisensi MIT, diserahkan pemilik ke asisten; singkat, umum, dan sejalan dengan Tauri (MIT/Apache-2.0). (2) Node.js tidak diperlukan: tampilan berupa file statis dan CLI bisa dipasang lewat Cargo. (3) Dependensi: `tauri` 2 (jendela), `tauri-build` 2 (membuat konteks saat build), `serde_json` 1 (hanya tes, sudah turunan Tauri); fitur bawaan Tauri dipakai apa adanya; turunannya terkunci di `Cargo.lock`. (4) Satu crate di `src-tauri/`, tanpa Cargo workspace, karena belum ada crate kedua. (5) Capabilities kosong. (6) Ikon sementara dibuat sendiri dengan ImageMagick (empat kotak). (7) `tauri` 2.13 butuh Rust 1.92 atau lebih baru.
- 2026-12-17, verifikasi CP1: `check.ps1` semua [OK], A1-A3 sesuai, CI hijau; `rustc` 1.100.1, `tauri-cli` 2.13.1.
- 2026-12-17, CP2 (v0.2.0): (1) TOML dipilih pemilik: bisa diberi komentar dan path Windows tidak perlu digandakan garis miringnya. (2) File di akar repo atas pilihan pemilik; lokasinya ditetapkan saat build, jadi bila folder repo dipindah, aplikasi harus di-build ulang. (3) Dependensi langsung baru: `serde` 1 dan `toml` 1 (disetujui; sebelumnya sudah dependensi turunan). (4) `id` hanya a-z, 0-9, `-`, `_`; `cwd` wajib absolut; `url` wajib `http`/`https` (diperiksa lagi saat dibuka di CP3). (5) Satu entri salah menolak seluruh file. (6) Alat bantu `examples/check_config.rs` untuk memeriksa file sendiri. Tampilan belum memakai konfigurasi (CP4).
- 2026-12-18, verifikasi CP2: `check.ps1` dan langkah manual sesuai, CI hijau; commit `345da42`, tag `v0.2.0`.
- 2026-12-18, CP3 (v0.3.0; cakupan CP tidak berubah): (1) Pemilik memutuskan: URL dibuka lewat `explorer.exe` tanpa dependensi baru; entri `program` tanpa konsol dan `server` dengan konsol terlihat; entri `server` menunggu port maksimal 15 detik. (2) Modul `launch.rs` terpisah dari Tauri. Perintah dan argumen dikirim terpisah ke sistem operasi, jadi `&`, `|`, `%`, dan spasi tidak diartikan lagi. (3) URL diperiksa ulang saat dibuka, dan untuk `server` sebelum server dijalankan. (4) Satu perintah Tauri `launch_app(id)`, dibuat `async` dengan `spawn_blocking` supaya jendela tidak membeku saat menunggu server; ini penyimpangan kecil dari kebiasaan "tanpa async" di guideline (itu kebiasaan Credential Manager, bukan aturan proyek ini). (5) Perintah itu didaftarkan di `build.rs` (app manifest) dan satu-satunya izin di capabilities adalah `allow-launch-app`; tes CP1 "tanpa izin" diganti. (6) Server yang berhenti dengan kode bukan nol saat ditunggu dilaporkan; keluar dengan kode 0 dianggap peluncur yang menyerahkan ke proses lain, jadi tetap ditunggu. Server yang tidak menjawab dibiarkan berjalan (belum ada tombol berhenti sampai CP5). (7) Folder kerja yang tidak ada diperiksa lebih dulu agar pesannya jelas. (8) Alat bantu `examples/launch_app.rs` dan program uji `examples/echo_args.rs`. (9) `src-tauri/permissions/autogenerated/` ditulis tauri-build di setiap build, jadi masuk `.gitignore`.
  Tidak ada perubahan dependensi, format data, atau profil release.
  Ukuran: sekitar 240 baris efektif kode produksi (perkiraan 200; selisihnya dari penantian port, yang sudah diumumkan +50). Diuji di sandbox Linux (Rust 1.97.1): 35 tes lulus, `fmt` dan `clippy -D warnings` bersih, `Cargo.lock` terkunci, build Tauri berhasil. BELUM diuji: cabang `cfg(windows)`, `explorer.exe`, perilaku jendela konsol, dan peluncuran sungguhan di Windows 11; itulah yang diverifikasi pemilik. CI Windows menjalankan tes peluncuran yang sama di Windows sungguhan.

## 13. Glosarium

- **CP (checkpoint):** satu unit kerja = satu chat = satu paket = satu commit = satu tag.
- **Tauri:** kerangka aplikasi desktop; bagian Rust mengurus sistem, tampilan memakai WebView2 bawaan Windows.
- **CSP:** aturan di tampilan yang membatasi sumber skrip dan aset yang boleh dimuat.
- **Capabilities:** daftar perintah Rust yang boleh dipanggil oleh tampilan.
