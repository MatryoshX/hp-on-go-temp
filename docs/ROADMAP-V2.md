# ROADMAP V2 - Homepage: pasang, rawat, dan amankan tool

Dibuat 2026-12-22. Fase lanjutan setelah CP1-CP5. Tingkat penerapan guideline: **Standar** (semula Ringan), ditambah **model ancaman tertulis** dari tingkat Ketat (disetujui pemilik 2026-12-22).

`docs/ROADMAP.md` tetap berlaku kecuali bagian yang disebut diganti di sini. Asisten membaca keduanya, lalu `docs/GUIDELINES.md`, di awal tiap sesi.

## 1. Tujuan

Homepage tidak hanya meluncurkan tool, tetapi juga memasang, merawat, dan memeriksa tool buatan pemilik sendiri.

## 2. Tool yang dikenal

| Tool | Repo | Bentuk | Perlakuan |
|---|---|---|---|
| cm (Credential Manager) | `MatryoshX/cm-on-go-temp` | Server lokal, membuka jendelanya sendiri | Hanya tinggal di flashdisk; vault di flashdisk dan tidak pernah disentuh Homepage |
| agje (Avatar Generator) | `MatryoshX/agje-on-go-temp` | GUI Tkinter (dan CLI) | Dipasang di komputer, dibungkus menjadi `.exe` |

Tool lain bisa menyusul. Selama tool asli belum siap, pengujian memakai **tool dummy** dan **data uji** (repo terpisah, dibuat saat CP yang membutuhkannya). cm diuji dengan **vault uji** di flashdisk uji.

## 3. Keputusan baru

| Hal | Keputusan (2026-12-22) |
|---|---|
| Tampil di dalam jendela Homepage | **Dikeluarkan** dari roadmap. Tool web terbuka di browser |
| Sumber pemasangan | Zip dari GitHub Releases, hanya akun `MatryoshX`. Bukan clone lalu build |
| cm di flashdisk | Kartu memeriksa flashdisk dan keberadaan `cm.exe` (akar drive atau `bin\`), mencocokkan SHA-256, lalu menjalankannya |
| Pasang cm | Dimulai dari Homepage: menjalankan `cm.exe` sumber dengan `install <drive> --yes`; cm sendiri yang menyalin dan memeriksa |
| Sidik jari | SHA-256 dengan pustaka `sha2` (dependensi baru, disetujui) |
| Update | Hanya atas permintaan (tombol), tidak otomatis |
| Folder data Homepage | `%LOCALAPPDATA%\Homepage` (tool terpasang, data tool, catatan sidik jari, log). `config.local.toml` tetap ditulis hanya oleh pemilik |

## 4. Perubahan terhadap kontrak lama

| Kontrak lama | Perubahan | Mulai |
|---|---|---|
| Aturan 7: tidak ada kebutuhan kripto | SHA-256 dari `sha2` (bukan algoritma buatan sendiri) | CP6 |
| Tampilan hanya mengirim id entri | Boleh juga mengirim pilihan dari daftar yang dibuat Rust (mis. huruf drive). Rust memeriksa ulang. Tetap tidak pernah mengirim path, perintah, atau URL | CP6 |
| Tidak ada koneksi keluar | Koneksi ke GitHub hanya saat pemilik menekan tombol unduh atau cek update | CP8 |
| Entri `server`: menunggu port lalu membuka URL | Port diperiksa dulu; bila sudah menjawab, server tidak dimulai dan URL tidak dibuka | CP5.1 |
| Di luar cakupan: installer, pembaruan otomatis | Pasang, hapus, dan update tool masuk cakupan; update **otomatis** tetap di luar cakupan | CP7 |

Empat perintah Tauri dan izin capabilities akan bertambah; tiap CP mendaftarkan perintah barunya beserta izinnya.

## 5. Model ancaman tambahan

**Dilindungi:**
- Unduhan yang rusak atau berbeda dari digest rilis ditolak.
- `cm.exe` di flashdisk yang berbeda dari yang disetujui tidak dijalankan tanpa persetujuan ulang.
- Zip yang mencoba menulis di luar folder pasang ditolak.
- Folder data tool dan vault tidak ikut terhapus saat update atau hapus.

**TIDAK dilindungi:**
- Akun GitHub yang dibajak: penyerang bisa merilis berkas beserta digestnya. Mitigasi di akun: 2FA/passkey dan *immutable releases*.
- Komputer yang sudah terinfeksi, atau orang yang bisa mengedit konfigurasi dan catatan sidik jari.
- Persetujuan pertama: bila file yang pertama disetujui sudah palsu, Homepage menganggapnya sah.
- Tool yang dipasang berjalan dengan hak akses penggunamu, tanpa sandbox.

## 6. Aturan tambahan

1. Tidak ada skrip instalasi dari paket, dan tidak meminta hak admin.
2. Pasang, update, hapus, dan persetujuan sidik jari selalu lewat konfirmasi.
3. Homepage hanya menghapus file yang ia pasang sendiri. Di flashdisk: `cm.exe` dan `README.txt`, tidak pernah vault.
4. Sidik jari diperiksa setiap kali tool yang dikelola Homepage (termasuk cm) diluncurkan.
5. Batas ukuran unduhan dan ekstraksi ditetapkan dan diuji.
6. Log aktivitas tidak memuat argumen perintah, token, atau isi data tool.
7. Format baru (konfigurasi, catatan pasang, `homepage.toml`) berversi, dengan fixture format lama bila berubah.

## 7. Daftar CP

Ukuran = perkiraan baris efektif, belum diukur.

### CP5.1 - Port server yang sudah dipakai (v0.5.1, sekitar 40)
Temuan dari pembacaan kode, **belum direproduksi**: bila port entri `server` sudah dipakai program lain, launcher menganggap server siap dan membuka halaman program itu.
- Selesai bila: tes mereproduksi masalahnya; port diperiksa sebelum server dimulai dan pesan error jelas; server milik launcher yang sedang berjalan tetap dibuka lagi seperti biasa.

### CP6 - Kartu cm di flashdisk (v0.6.0, sekitar 300)
- Isi: jenis entri flashdisk, pencarian drive (selain drive Windows), sidik jari dan persetujuan, folder data.
- Dependensi baru: `sha2`.
- Diputuskan di awal CP: format konfigurasi (usul: versi 2, versi 1 tetap dibaca), tampilan bila ada lebih dari satu drive.
- Selesai bila: tanpa flashdisk muncul pesan jelas; `cm.exe` yang diubah satu byte tidak dijalankan tanpa persetujuan; flashdisk dengan huruf drive lain tetap ditemukan; vault tidak berubah.

### CP7 - Kontrak tool dan pasang dari zip lokal (v0.7.0, sekitar 550)
- Isi: `homepage.toml` (id, nama, versi, jenis, perintah), jenis `console` (terminal tetap terbuka), folder data per tool, pasang dan hapus dari zip lokal, pasang cm ke flashdisk.
- Diputuskan di awal CP: cara memilih zip (usul: folder `inbox` di folder data, tanpa dependensi dialog), pustaka atau alat ekstraksi. Dipecah bila perkiraan naik di atas 600.
- Selesai bila: pasang lalu hapus tidak menyisakan file program dan tidak menghapus data; zip dengan path keluar folder ditolak; paket tanpa `homepage.toml` yang sah ditolak; pasang cm ke flashdisk uji tidak menyentuh vault.

### CP8 - Unduh dari GitHub Releases (v0.8.0, sekitar 400)
- Isi: unduh rilis, cocokkan SHA-256, pasang lewat jalur CP7.
- Diputuskan di awal CP: pustaka HTTP atau `curl.exe` bawaan Windows; penanganan batas permintaan API GitHub.
- Prasyarat: repo tool punya workflow rilis.
- Selesai bila: rilis dummy terpasang; digest yang tidak cocok ditolak tanpa sisa file; akun selain `MatryoshX` ditolak; tanpa internet muncul pesan jelas.

### CP9 - Update dan rollback (v0.9.0, sekitar 300)
- Isi: cek update dengan catatan rilis, update, cadangan folder data sebelum update, rollback, update cm di flashdisk.
- Selesai bila: dummy v0.1.0 naik ke v0.2.0 lalu kembali; update yang gagal meninggalkan versi lama tetap jalan; data tidak hilang.

### CP10 - Perawatan (v0.10.0, sekitar 300)
- Isi: periksa dan perbaiki, log aktivitas, ukuran terpakai, pembersihan versi lama.
- Selesai bila: file yang diubah atau hilang terdeteksi dan bisa dipasang ulang; pembersihan tidak menghapus versi aktif atau data.

### CP11 - Rilis 1.0 (v1.0.0, sekitar 200)
- Isi: `.exe` untuk pemakaian harian (tanpa `cargo tauri dev`), lokasi konfigurasi tidak bergantung folder repo, satu instance, `cargo audit` di CI, tinjauan keamanan.
- Selesai bila: `.exe` berjalan dari luar folder repo; membuka kedua kali tidak membuat instance baru; CI audit hijau.

## 8. Tingkat Standar: yang berubah dalam cara kerja

- Tiap CP menyertakan `scripts/verify-cpN.ps1` selain `check.ps1` (guideline bagian 6.2) dan `APPLY.md`.
- Commit `CPn: deskripsi`; tag `vX.Y.Z` beranotasi.

## 9. Panduan memilih bentuk tool baru (usulan, bukan aturan)

| Kebutuhan tool | Bentuk |
|---|---|
| Menyimpan rahasia | Jendela sendiri |
| Mengubah atau menghapus banyak file, bicara dengan perangkat | Jendela desktop |
| Sekali jalan, sedikit interaksi | CLI (didukung mulai CP7) |
| Selain itu | Web lokal |

Agar mudah dikelola: data disimpan di folder yang diberikan lewat argumen, punya `--version`, satu `.exe`, dirilis sebagai zip berisi `homepage.toml` (bentuk pastinya dikunci di CP7).

## 10. Di luar cakupan dan backlog

- **Di luar cakupan:** tampil di dalam jendela Homepage, update otomatis, clone lalu build, akun GitHub lain, telemetri.
- **Backlog:** tanda tangan rilis (kunci privat offline), ekspor dan impor daftar tool, panel keluaran CLI di dalam Homepage.

## 11. Pelacak status

| CP | Status | Tag git | Tanggal |
|---|---|---|---|
| Dokumen V2 | Selesai | (tanpa tag, commit non-CP) | - |
| CP5.1 | Menunggu verifikasi pemilik | v0.5.1 | - |
| CP6 | Direncanakan | - | - |
| CP7 | Direncanakan | - | - |
| CP8 | Direncanakan | - | - |
| CP9 | Direncanakan | - | - |
| CP10 | Direncanakan | - | - |
| CP11 | Direncanakan | - | - |

## 12. Catatan perubahan

- 2026-12-22, dokumen V2: disusun dari diskusi perencanaan. (1) Tampil di dalam jendela dikeluarkan atas keputusan pemilik: cm menolak dibingkai dan agje adalah jendela Tkinter, jadi belum ada tool yang bisa memakainya. (2) Zip dari Releases dipilih daripada clone lalu build. (3) cm tetap hanya di flashdisk. (4) Tingkat naik ke Standar karena Homepage akan mengunduh dan menjalankan program. Belum ada kode yang ditulis; repo agje dan cm baru dibaca, belum ada yang dijalankan.
- 2026-12-25, CP5.1 (v0.5.1; cakupan CP tidak berubah): (1) Masalah direproduksi dengan tes sebelum diperbaiki: port yang dipegang program lain membuat launcher melanjutkan sampai membuka URL. (2) Port loopback dicoba sambung sebelum server dimulai; bila menjawab, muncul error berisi nomor port. Pemeriksaan "server milik sendiri masih berjalan" tetap lebih dulu. URL non-loopback tidak diperiksa. (3) Konsekuensi: server yang tersisa dari sesi launcher sebelumnya, atau yang menyerahkan tugas ke proses lain lalu keluar, kini memunculkan error saat kartunya diklik (dulu halamannya dibuka). Harus ditutup manual. (4) Ini bukan perlindungan terhadap program jahat: program lain masih bisa mengambil port di antara pemeriksaan dan saat server mulai. (5) Tiga tes lama membuka port sebelum server dimulai, jadi program uji `echo_args` mendapat opsi `--listen=PORT` dan membuka portnya sendiri. (6) `scripts/verify-cp5-1.ps1` pertama kali dibuat (bagian 8), fungsi bersama di `scripts/common.ps1`.
  Tidak ada perubahan dependensi, format data, atau profil release.

