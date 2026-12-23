# ROADMAP - Homepage (launcher desktop)

Dibuat 2026-12-14. Tingkat penerapan guideline: **Ringan** (lihat `docs/GUIDELINES.md` bagian 1). Dokumen ini dibaca pemilik dan asisten AI di awal setiap sesi.

**Fase CP1-CP5 selesai.** Fase lanjutan ada di `docs/ROADMAP-V2.md`.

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
| Jembatan tampilan ke Rust | `withGlobalTauri: true` (objek `window.__TAURI__`), karena tampilan tanpa bundler tidak bisa mengimpor pustaka Tauri. Empat perintah: `list_apps` (mengirim id, nama, kategori, jenis; tidak pernah perintah, argumen, folder, atau URL), `launch_app` (disetujui pemilik 2026-12-20, CP4), serta `running_apps` (id server yang berjalan) dan `stop_app` (hanya id; disetujui pemilik 2026-12-21, CP5) |
| Ikon kartu | Huruf awal nama dalam kotak berwarna (enam warna token CSS, dipilih dari id); tanpa berkas gambar, CSP tidak berubah (diputuskan pemilik 2026-12-21, CP5) |
| Kategori dan pencarian | Bidang opsional `category` di konfigurasi (format tetap versi 1); kartu dikelompokkan per kategori, tanpa kategori di bagian "Other" bila ada judul lain; pencarian di tampilan mencocokkan nama dan kategori (CP5) |
| Status dan berhenti (`server`) | Rust mencatat proses server yang ia mulai; tampilan menanyakan daftarnya tiap 2 detik; Stop mengakhiri proses beserta anak-anaknya (`taskkill /T /F` di Windows); klik kartu server yang berjalan hanya membuka URL-nya lagi (diputuskan pemilik 2026-12-21, CP5) |
| Tema | Mengikuti pengaturan terang atau gelap Windows; warna lewat token CSS yang diuji kontrasnya (disetujui pemilik 2026-12-20, CP4) |
| Membuka URL | Memanggil `rundll32.exe url.dll,FileProtocolHandler <url>` langsung (tanpa shell, tanpa dependensi baru). Semula `explorer.exe` (2026-12-18), diganti di CP3.1 karena URL dengan `&` membuka File Explorer (disetujui pemilik 2026-12-20) |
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

Tidak ada. CP5 tidak dipecah (diputuskan pemilik 2026-12-21; sekitar 300 baris, di bawah batas 600).

## 4. Model ancaman (jujur)

**Dilindungi:**
- Tampilan tidak bisa menjalankan perintah sembarang; hanya id entri yang ada di daftar.
- Nama atau teks di konfigurasi tidak bisa menyisipkan kode ke tampilan (`textContent`, CSP ketat).
- Karakter khusus di argumen tidak berubah menjadi perintah lain (tanpa shell).
- Tidak ada koneksi keluar dari launcher itu sendiri, tidak ada telemetri, tidak ada CDN. Menunggu server hanya mencoba `localhost` dan alamat loopback; untuk host lain URL dibuka tanpa menunggu.
- Pesan error tidak memuat argumen perintah maupun URL (bisa berisi token).
- Yang dikirim ke tampilan hanya id, nama, kategori, dan jenis entri. Perintah, argumen, folder kerja, dan URL tetap di Rust (diuji).

- Tombol Stop hanya bisa mengakhiri proses `server` yang dimulai launcher ini dan masih tercatat; id lain ditolak.

**TIDAK dilindungi:**
- Siapa pun atau program apa pun yang bisa mengedit file konfigurasi bisa membuat launcher menjalankan program apa pun. Perlindungannya adalah izin file Windows, bukan fitur launcher.
- Program yang diluncurkan berjalan dengan hak akses penggunamu, tanpa sandbox.
- Skrip apa pun yang berjalan di jendela bisa memanggil empat perintah di atas lewat `window.__TAURI__`. Perlindungannya: CSP (tidak ada skrip dari luar), tidak ada `innerHTML`, dan capabilities yang hanya mengizinkan empat perintah itu.
- Komputer yang sudah terinfeksi.
- Server yang dimulai sebelum launcher ditutup tidak tercatat lagi setelah launcher dibuka ulang (prosesnya tetap berjalan dan tidak bisa dihentikan dari launcher). Server yang menyerahkan tugas ke proses lain lalu keluar sendiri juga tidak terlacak.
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

### CP3.1 - Perbaikan temuan CP3 (v0.3.1, sekitar 40 baris)
- Isi: pembuka URL diganti ke `rundll32 url.dll,FileProtocolHandler`; URL berisi tanda kutip ditolak; tes peluncuran mencari program uji lewat cargo; `actions/checkout` ke v6.
- Dependensi baru: tidak ada.
- Selesai bila:
  - `scripts/check.ps1` semua `[OK]` di komputer dan CI hijau.
  - Manual: URL dengan `?`, `&`, `=`, `%20`, dan `#` terbuka utuh di browser, dan File Explorer tidak terbuka (B1-B3).

### CP4 - Tampilan kartu (v0.4.0, sekitar 250 baris)
- Isi: daftar kartu dari konfigurasi, tombol terhubung ke perintah Rust, tampilan error.
- Dependensi baru: tidak ada.
- Konsep yang muncul: `window.__TAURI__` dan `withGlobalTauri` (cara JS biasa memanggil Rust), `textContent` vs `innerHTML` (mencegah penyisipan HTML), atribut `hidden` dan urutan prioritas CSS, rasio kontras warna, `prefers-color-scheme`, `async`/`await` di JS.
- Selesai bila:
  - Tidak ada `innerHTML` di berkas JS (tes pemindai); tidak ada sumber eksternal.
  - Atribut `hidden` benar-benar menyembunyikan elemen (tes).
  - Kontras warna minimal 4,5:1, dihitung dari token CSS (tes).
  - Manual: klik kartu menjalankan aplikasi yang benar.

### CP5 - Poles (v0.5.0, sekitar 300 baris, tidak dipecah)
- Isi: ikon huruf awal berwarna, kategori, pencarian, status server lokal, tombol berhenti untuk entri `server`.
- Dependensi baru: tidak ada.
- Konsep yang muncul: proses anak dan pohon proses (kenapa mematikan satu proses tidak cukup), `taskkill`, penyimpanan keadaan bersama di Rust (`Mutex`), polling berkala dari tampilan, bidang opsional di format berversi.
- Selesai bila:
  - Kategori opsional: `category` kosong ditolak, bidang yang tidak ada tetap berlaku; kartu dikelompokkan dan yang tanpa kategori di bagian "Other" (tes).
  - Pencarian menyembunyikan kartu yang tidak cocok dan grup kosong, status kartu tidak hilang (diuji di DOM tiruan).
  - `running_apps` dan `stop_app` mengirim dan menerima hanya id; capabilities tepat empat izin; tidak ada `innerHTML` dan kontras minimal 4,5:1 termasuk ikon (tes).
  - Server yang dimulai tercatat; dimulai dua kali tidak menjalankan proses kedua; yang tidak menjawab tetap bisa dihentikan; yang mati di awal tidak tercatat (tes).
  - Manual: Stop menutup server beserta konsolnya dan proses anaknya (mis. `npm.cmd` dan `node`), tanpa proses sisa di Task Manager (D1-D8, di `APPLY.md`).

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
| CP3 | Selesai (diverifikasi pemilik di Windows 11; temuan A3 dan CI diperbaiki di CP3.1) | v0.3.0 | 2026-12-20 |
| CP3.1 | Selesai (diverifikasi pemilik di Windows 11) | v0.3.1 | 2026-12-20 |
| CP4 | Selesai (diverifikasi pemilik di Windows 11) | v0.4.0 | 2026-12-20 |
| CP5 | Selesai (diverifikasi pemilik di Windows 11) | v0.5.0 | 2026-12-21 |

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
- 2026-12-22, verifikasi CP5: `check.ps1` semua `[OK]`; D1-D8 sesuai; CI hijau; commit `7a1f369`, tag `v0.5.0`.

## 13. Glosarium

- **CP (checkpoint):** satu unit kerja = satu chat = satu paket = satu commit = satu tag.
- **Tauri:** kerangka aplikasi desktop; bagian Rust mengurus sistem, tampilan memakai WebView2 bawaan Windows.
- **CSP:** aturan di tampilan yang membatasi sumber skrip dan aset yang boleh dimuat.
- **Capabilities:** daftar perintah Rust yang boleh dipanggil oleh tampilan.
- 2026-12-20, verifikasi CP3: `check.ps1` semua `[OK]`; A1-A2 dan A5-A7 sesuai; A4 sesuai (konsol server terlihat dengan log). Temuan: (A3) URL `https://example.com/?a=1&b=2` membuka File Explorer, bukan browser, sedangkan URL lain terbuka normal; (CI) 7 dari 9 tes di `tests/launch_process.rs` gagal di runner Windows karena `echo_args.exe` tidak ditemukan. Keduanya diperbaiki di CP3.1.
- 2026-12-20, CP3.1 (v0.3.1; perbaikan CP3, cakupan CP lain tidak berubah): (1) Pemilik setuju mengganti pembuka URL dari `explorer.exe` ke `rundll32.exe url.dll,FileProtocolHandler`, dengan syarat lulus uji manual (B1-B3). Penyebab pasti `explorer.exe` salah membaca URL itu belum diketahui; yang terukur hanya gejalanya. (2) `launch.rs` memakai struktur `Opener` (program dan argumen tetap sebelum URL) supaya tes bisa mengganti pembuka dan mengecek urutan argumennya. (3) URL berisi tanda kutip `"` ditolak (`BadUrl`), karena `rundll32` memecah ulang baris perintahnya dan tanda kutip bisa mengakhiri URL lebih awal; URL asli menulisnya `%22`. Ini membatasi `launch`, sedangkan validator konfigurasi (CP2) belum memeriksanya, jadi entri seperti itu lolos config tetapi ditolak saat dibuka. (4) CI: tes mencari program uji dari lokasi file tes. Dengan Rust 1.100.1 file tes ada di `target/debug/build/homepage/<hash>/out/`, bukan di sebelah `examples/`; kegagalan direproduksi di sandbox Linux dengan versi yang sama (7 dari 9 gagal). Sekarang tes menjalankan `cargo build --example echo_args --message-format=json` dan membaca lokasi file dari keluarannya, sehingga tidak bergantung pada susunan folder. Mengapa tes itu lulus di komputer pemilik belum diketahui. (5) `actions/checkout` v4 ke v6 (Node 24) untuk menghilangkan peringatan Node.js 20.
  Tidak ada perubahan dependensi, format data, atau profil release.
  Ukuran: sekitar 35 baris efektif kode produksi (perkiraan 40). Diuji di sandbox Linux (Rust 1.100.1): 36 tes lulus (35 lama, 1 baru), `fmt` dan `clippy -D warnings` bersih, `Cargo.lock` terkunci.
  BELUM diuji: `rundll32.exe` dan perilaku URL di Windows 11 (B1-B3), cabang `cfg(windows)`, `check.ps1`, dan workflow CI dengan `checkout@v6` sampai berjalan di GitHub; itulah yang diverifikasi pemilik.
- 2026-12-20, verifikasi CP3.1: `check.ps1` semua `[OK]`; B1-B5 sesuai; CI hijau dan peringatan Node.js hilang; commit `c6a10cc`, tag `v0.3.1`.
- 2026-12-20, CP4 (v0.4.0; cakupan CP tidak berubah): (1) Pemilik menyetujui lima keputusan sebelum kode ditulis: perintah `list_apps` yang hanya mengirim id, nama, dan jenis; `withGlobalTauri: true`; error konfigurasi sebagai panel dan error peluncuran di kartu yang diklik (entri `server` menampilkan "Starting..." dan kartunya dikunci selama menunggu); tema mengikuti Windows; tes tampilan ditulis di Rust. (2) Modul `view.rs` (terpisah dari Tauri) membuat daftar ringkas; tes memastikan perintah, argumen, folder, dan URL tidak ikut terkirim. (3) `withGlobalTauri` dipilih karena tampilan tanpa bundler tidak bisa mengimpor pustaka Tauri; ini melonggarkan konfigurasi Tauri sedikit, dan sebagai gantinya capabilities tetap hanya dua izin (`allow-launch-app`, `allow-list-apps`) dan CSP tidak berubah. Aturan keamanan bagian 5 tidak diubah; bagian 3 dan 4 hanya ditambah penjelasan. (4) Tes baru di `tests/frontend.rs`: pemindai kata terlarang di semua berkas `.js` (`innerHTML`, `eval(`, `fetch(` dan sejenisnya) dengan tes bahwa pemindainya sendiri bekerja; tidak ada sumber luar atau skrip dan gaya sebaris; aturan `[hidden]` ada dan elemen yang ditampilkan skrip mulai tersembunyi; kontras minimal 4,5:1 untuk delapan pasangan warna di tema terang dan gelap, dihitung dari token `#rrggbb` di CSS (rumus dicek dengan nilai baku 21:1 dan 4,5:1); setiap `var(--x)` terdefinisi; perintah yang dipanggil `app.js` persis `launch_app` dan `list_apps` dan keduanya punya izin di capabilities. (5) Tes keamanan CP3 disesuaikan: dua izin, dua perintah terdaftar, dan `withGlobalTauri` aktif. (6) Versi 0.4.0 di `Cargo.toml`, `tauri.conf.json`, `CHANGELOG.md`, dan `Cargo.lock` (hanya baris versi `homepage`).
  Tidak ada perubahan dependensi, format data, atau profil release.
  Ukuran: sekitar 242 baris efektif di luar tes dan komentar (perkiraan 250): CSS 124, JS 62, HTML 24, Rust 32 (`view.rs` 23, `lib.rs` 9). CSS paling besar karena dua tema dan status fokus, nonaktif, dan error.
  Diuji di sandbox Linux (Rust 1.100.1): 49 tes lulus (36 lama, 13 baru), `fmt` dan `clippy -D warnings` bersih, `--locked` lulus. Lima kerusakan sengaja (`innerHTML` di JS, warna kontras rendah, aturan `[hidden]` dihapus, skrip dari luar, perintah tidak dikenal) masing-masing digagalkan oleh tes yang tepat. Perilaku `app.js` diuji di DOM tiruan (jsdom, Node 22, 13 pemeriksaan, di luar repo): kartu digambar, nama berisi HTML tampil sebagai teks, klik hanya mengirim id, status "Starting..." lalu "Started.", error tampil di kartu yang diklik saja, panel error konfigurasi, daftar kosong, dan halaman dibuka tanpa jembatan Tauri.
  BELUM diuji: jendela WebView2 sebenarnya di Windows 11 (tampilan visual, tema gelap, `window.__TAURI__` saat berjalan), klik kartu yang menjalankan aplikasi sungguhan, `check.ps1`, dan CI Windows dengan tes baru; itulah yang diverifikasi pemilik (C1-C8).
- 2026-12-21, verifikasi CP4: `check.ps1` semua `[OK]`; C1-C8 sesuai; CI hijau; commit `796b72a`, tag `v0.4.0`.
- 2026-12-21, CP5 (v0.5.0; cakupan CP5 ditetapkan di awal chat): (1) Pemilik memutuskan: ikon huruf awal berwarna (tanpa berkas, CSP tetap), status dan Stop untuk `server` secara lengkap (mengakhiri seluruh pohon proses), dan CP5 tidak dipecah. (2) `category` ditambahkan sebagai bidang opsional tanpa menaikkan versi format. Konsekuensi: build lama menolak file yang memuat `category` (`deny_unknown_fields`); launcher tidak pernah menulis file konfigurasi, jadi tidak ada data yang hilang. Kategori dipotong spasinya dan kosong ditolak. (3) Modul baru `running.rs` (terpisah dari Tauri) mencatat `Child` per id dalam `Mutex`; `run_tracked` mencatat server segera setelah dimulai, apa pun hasil penantian port, sehingga server yang lambat atau diam tetap bisa dihentikan (sebelumnya dilepas begitu saja, lihat catatan CP3 poin 6). Server yang sudah berjalan tidak dimulai dua kali: URL-nya hanya dibuka lagi. (4) Stop di Windows memakai `taskkill.exe /PID n /T /F` langsung (tanpa shell, tanpa jendela, tanpa dependensi baru) karena `Child::kill` hanya mengakhiri proses induk dan meninggalkan anaknya; di sistem lain `Child::kill` (hanya untuk tes). Bila `taskkill` gagal dan proses masih hidup, proses tetap tercatat dan bisa dicoba lagi. (5) Dua perintah baru, `running_apps` dan `stop_app`, didaftarkan di `build.rs` dan diizinkan di capabilities (kini empat izin); aturan keamanan bagian 5 tidak berubah, bagian 3 dan 4 diperbarui. Tes keamanan dan tes tampilan disesuaikan ke empat perintah dan membandingkan daftar tanpa peduli pemecahan baris `rustfmt`. (6) Tampilan: kartu digambar sekali lalu hanya disembunyikan atau ditampilkan oleh pencarian (status tidak hilang); status server ditanyakan tiap 2 detik dan gagalnya satu pertanyaan mempertahankan tampilan terakhir; enam warna ikon berupa token CSS, teks ikon dan teks "Running" ikut tes kontras 4,5:1 di kedua tema. (7) `echo_args` mendapat opsi `--stay` (hidup semenit) untuk tes server.
  Tidak ada perubahan dependensi, format data (selain bidang opsional di atas), atau profil release.
  Ukuran: sekitar 295 baris efektif di luar tes dan komentar (perkiraan 300): Rust 122, JS 90, CSS 79, HTML 4. Diuji di sandbox Linux (Rust 1.100.1): 63 tes lulus (49 lama, 14 baru: 6 `running`, 3 konfigurasi, 5 peluncuran), `fmt` dan `clippy -D warnings` bersih, `--locked` lulus. Empat kerusakan sengaja (warna ikon berkontras rendah, izin `stop_app` dihapus, `innerHTML` di JS, elemen pencarian tidak tersembunyi) masing-masing digagalkan oleh tes yang tepat. Perilaku `app.js` diuji di DOM tiruan (jsdom, Node 22, 38 pemeriksaan, di luar repo): pengelompokan dan judul, ikon dari nama berisi HTML atau huruf Jepang, pencarian (nama, kategori, tanpa hasil, spasi saja), status tidak hilang setelah pencarian, status Running dan tombol Stop, hanya id yang dikirim, error Stop tampil di kartunya saja, polling menangkap perubahan dan bertahan saat satu pertanyaan gagal, tanpa polling bila tidak ada server.
  BELUM diuji: `taskkill` dan pohon proses di Windows 11 (inti fitur Stop), `ping.exe` sebagai proses tes di Windows, jendela WebView2 sebenarnya (tampilan, tema gelap, ikon, kolom cari), perilaku server dengan konsol terlihat saat dihentikan, `check.ps1`, dan CI Windows dengan tes baru; itulah yang diverifikasi pemilik (D1-D8).
