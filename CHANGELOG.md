# Changelog

Terbaru di atas. Rincian keputusan ada di catatan perubahan `docs/ROADMAP.md`.

## 0.5.1

- CP5.1: entri `server` lokal tidak dimulai bila portnya sudah dipakai; muncul pesan error, dan halaman program lain tidak lagi dibuka. Server yang dimulai launcher ini dan masih berjalan tetap dibuka lagi seperti biasa.

## 0.5.0

- CP5: kartu punya ikon huruf awal berwarna; kategori opsional (`category`) mengelompokkan kartu; kolom pencarian; entri `server` menampilkan status "Running" dan tombol Stop yang mengakhiri proses beserta anak-anaknya; klik kartu server yang sedang berjalan hanya membuka URL-nya lagi; dua perintah baru `stop_app` dan `running_apps`.

## 0.4.0

- CP4: tampilan kartu dari `config.local.toml` (terang atau gelap mengikuti Windows); perintah `list_apps` (hanya id, nama, jenis); error konfigurasi dan peluncuran tampil di jendela; tes tampilan (tanpa `innerHTML`, tanpa sumber luar, `hidden`, kontras 4,5:1).

## 0.3.1

- CP3.1: URL dibuka lewat `rundll32 url.dll,FileProtocolHandler` (URL dengan `&` tidak lagi membuka File Explorer); URL berisi tanda kutip ditolak; tes peluncuran menanyakan lokasi program uji ke cargo (CI hijau); `actions/checkout` naik ke v6.

## 0.3.0

- CP3: peluncuran program, URL, dan server lokal berdasarkan id (tanpa shell); perintah Tauri `launch_app`; alat `launch_app`.

## 0.2.0

- CP2: daftar aplikasi dalam TOML berversi (`config.local.toml`), validator, contoh, dan alat periksa.

## 0.1.0

- CP1: kerangka Tauri v2, jendela kosong, CSP ketat, `check.ps1`, CI, lisensi MIT.
- Dokumen awal: ROADMAP, GUIDELINES, README.
