# Guideline Proyek Coding dan Git

Versi 1.1 | 11 Desember 2026 | Disusun dari repo Credential Manager (`MatryoshX/cm-on-go-temp`, sampai commit `679ec04` = CP13.1)

### Yang berubah di versi 1.1

- **Netral bahasa.** Bagian 7 tidak lagi mengandaikan Rust; bagian 7.2 memuat peta alat untuk 12 bahasa dan 7.3 menjelaskan mana aturan yang bergantung bahasa dan mana yang tidak.
- **Baru:** bagian 5.4 (branch, issue, dan pull request untuk proyek satu orang), bagian 6.5 (CI/CD), Lampiran E (templat CI).
- **Tag ringan vs beranotasi** dijelaskan dan diuji langsung (bagian 5.1).
- **Dua nama author di CM** bukan lagi "celah": penyebabnya identitas dummy di awal, sudah diganti (bagian 5.3).
- Bagian 14 sekarang mencatat penerapan nyata di Avatar Generator (CP3, v0.2.1).

## Cara memakai dokumen ini

- Taruh file ini di context project (project knowledge) atau di `docs/GUIDELINES.md` pada repo. Guideline ini berlaku untuk bahasa pemrograman apa pun (bagian 7.2 dan 7.3). Bagian 0 sudah cukup bila hanya
  ingin menempelkan ringkasan ke instruksi project. Bagian 11 adalah aturan lengkap untuk asisten AI.
- Sumber yang dibaca: `README.md`, `docs/ROADMAP.md`, `docs/ROADMAP-V2.md`, `docs/SETUP-WINDOWS.md`, `docs/FONTS.md`, daftar dokumen
  lain di `docs/`, `scripts/common.ps1`, `scripts/verify-cp12.ps1`, `.gitignore`, `.gitattributes`, `Cargo.toml`, dan riwayat git
  (20 commit, 19 tag).
- Dua label dipakai di seluruh dokumen:
  - **[CM]** = praktik yang benar-benar terlihat di repo Credential Manager.
  - **[Saran]** = tambahan dari saya (penyusun dokumen ini), belum dipakai di CM. Boleh diterima, diubah, atau dibuang.
- Isi yang khusus Credential Manager (Windows, flashdisk, vault, PowerShell, Rust) sudah diabstraksikan; contoh Rust dan Python ditandai sebagai contoh. Detail teknis yang berguna
  sebagai pelajaran dikumpulkan di bagian 12.
- Bila sebuah proyek perlu menyimpang dari guideline ini, catat penyimpangannya di dokumen acuan proyek itu (bagian 2) beserta alasannya.

---

## 0. Ringkasan (siap ditempel ke instruksi project)

1. **Satu dokumen acuan** (`docs/ROADMAP.md`) memuat keputusan terkunci, aturan, daftar checkpoint, pelacak status, dan catatan perubahan. Asisten membacanya di awal setiap sesi.
2. **Kerja per checkpoint (CP):** satu CP = satu chat = satu paket = satu commit = satu tag.
3. **Nomor CP tidak berubah.** Koreksi dan tambahan memakai akhiran (`CP9.1`). Tidak ada penyisipan atau penomoran ulang. CP yang belum dikerjakan boleh berubah atas keputusan pemilik, dan perubahannya dicatat.
4. **Ukuran dinyatakan di awal** setiap CP. Bila perkiraan melebihi sekitar 600 baris efektif, usulkan dipecah (tiap bagian tidak di bawah sekitar 250). Ukuran sebenarnya dilaporkan apa adanya, tidak ditambah-tambah.
5. **Setiap CP punya "Selesai bila"** yang bisa diuji, bukan perasaan.
6. **Paket dikirim dengan `APPLY.md`:** apa yang berubah, cara menerapkan, cara memverifikasi, cara kembali.
7. **Verifikasi dua lapis:** skrip otomatis, lalu langkah manual berlabel yang dijalankan pemilik di mesin targetnya. Status "Selesai" baru ditulis setelah pemilik melapor.
8. **Lapor jujur:** katakan apa yang sudah diuji (dan di mana) dan apa yang BELUM diuji.
9. **Kode bersih:** formatter dan linter bersih tiap paket, tes di file terpisah, tanpa kode mati, komentar menjelaskan alasan, visibilitas secukupnya, logika bisnis terpisah dari HTTP/UI.
10. **Dependensi sedikit.** Tambahan butuh alasan tertulis dan persetujuan pemilik. Aset pihak ketiga dicatat asal, versi, lisensi, dan cara membuat ulangnya.
11. **Rahasia tidak pernah** masuk git, log, pesan error, atau argumen perintah. Pengujian memakai data uji. Asisten tidak pernah meminta kredensial asli.
12. **Format data berversi,** dengan migrasi otomatis dan tes memakai fixture format lama.
13. **Git:** commit satu baris `CPn: deskripsi`, tag (`cpN`, dan `vX.Y.Z` beranotasi untuk rilis), tidak menulis ulang riwayat yang sudah di-push, penyimpangan dicatat (bukan disembunyikan).
14. **Bahasa:** kode dan komentar Inggris, teks program Inggris, dokumen `.md`/`.txt` dan pesan skrip Indonesia (default; boleh diganti per proyek).
15. **Setiap keputusan penting** dicatat di catatan perubahan beserta alasan dan angka hasil ukur, bukan hanya hasilnya.
16. **Satu perintah `check`** (format, lint, tes, versi) yang sama dijalankan di komputer dan di CI.

---

## 1. Tingkat penerapan

Tidak semua proyek butuh seluruh aturan. Pilih satu tingkat di awal dan tulis di dokumen acuan.

| Tingkat | Cocok untuk | Yang dipakai |
|---|---|---|
| **Ringan** [Saran] | Skrip atau alat kecil untuk diri sendiri (mis. generator gambar) | Bagian 0, README dengan status singkat, `CHANGELOG.md`, tag `vX.Y.Z` (tanpa tag `cpN`), format commit, satu perintah `check` (lint, tes asap), CI ringan, laporan jujur, `.gitignore`, `NOTICE.md` dan dokumen asal-usul data bila ada pihak ketiga |
| **Standar** | Aplikasi dengan banyak fitur yang dikerjakan bertahap | Semua di tingkat Ringan, ditambah ROADMAP dengan CP, `APPLY.md`, skrip verifikasi per CP, pelacak status, catatan perubahan |
| **Ketat** [CM] | Aplikasi yang menyimpan rahasia atau data penting pengguna | Semua di tingkat Standar, ditambah model ancaman, aturan keamanan terkunci, kebijakan `unsafe`, persetujuan dependensi, fixture migrasi, verifikasi wajib di mesin target |

Credential Manager memakai tingkat **Ketat**. Catatan: pembagian tiga tingkat ini adalah usulan saya [Saran]; repo CM sendiri tidak membedakan tingkat.

---

## 2. Dokumen acuan proyek

[CM] Dokumen ini ditulis untuk dibaca pemilik **dan** asisten AI. Letaknya di repo, bukan hanya di chat, supaya sesi baru bisa melanjutkan.

| File | Isi | Catatan |
|---|---|---|
| `README.md` | Ringkasan proyek, status, konvensi bahasa, indeks dokumen, cara pakai singkat, struktur tes, aturan penting | Pintu masuk. Jaga agar status tetap ringkas (lihat bagian 13) |
| `docs/ROADMAP.md` | Ringkasan, konteks pemilik, keputusan terkunci, model ancaman, aturan keamanan, struktur target, daftar CP dengan "selesai bila", aturan konsistensi, format paket, aturan asisten, pelacak, catatan perubahan, glosarium | Acuan tunggal. Dibekukan setelah fasenya selesai |
| `docs/ROADMAP-V2.md` | Fase lanjutan: tujuan, keputusan baru, perubahan terhadap kontrak lama, aturan tambahan, pemetaan CP, pelacak dan catatan perubahan fase ini | Dibuat saat fase pertama selesai, supaya dokumen lama tidak ditulis ulang. Aturan lama tetap berlaku kecuali disebut diganti |
| `docs/SETUP-<OS>.md` | Memasang alat dari nol, langkah demi langkah, tabel masalah umum, konsep teknis yang muncul | Ditulis untuk pemilik non-programmer |
| `docs/PANDUAN-*.md`, `BACKUP-*.md`, `...-HILANG.md` | Panduan pemakaian, pemulihan, prosedur darurat | Menyatakan juga apa yang TIDAK dilindungi |
| `docs/FONTS.md`, `docs/ICONS.md` | Asal, versi, lisensi, dan cara membuat ulang aset pihak ketiga yang ikut dikemas | Pola yang layak ditiru untuk aset apa pun (contoh di Avatar Generator: `docs/DATA.md`) |
| `CHANGELOG.md` [Saran] | Satu sampai tiga baris per versi, terbaru di atas | Ringkas; rincian keputusan tetap di catatan perubahan roadmap. Versi program dan entri teratas harus sama |
| `scripts/` | Skrip verifikasi per CP, skrip build, fungsi bersama | Lihat bagian 6 |

### Isi minimum `ROADMAP.md`

1. **Ringkasan** satu paragraf.
2. **Konteks pemilik:** tingkat pengalaman, OS, editor, cara memakai hasilnya. Ini menentukan gaya penjelasan asisten.
3. **Keputusan terkunci** (tabel: hal dan keputusan): bahasa pemrograman, OS target, antarmuka, pustaka utama, skema versi, lokasi data.
4. **Model ancaman** (untuk tingkat Ketat): apa yang dilindungi, dan apa yang secara jujur TIDAK dilindungi.
5. **Aturan keamanan yang tidak boleh dilanggar** (daftar bernomor).
6. **Struktur target** folder dan keluaran akhir.
7. **Daftar CP:** isi, perkiraan ukuran, dependensi baru, konsep yang muncul, dan **"Selesai bila"**.
8. **Di luar cakupan**, supaya permintaan fitur tidak merayap masuk diam-diam.
9. **Aturan konsistensi** (bagian 3.2), **format paket** (bagian 4), **aturan asisten AI** (bagian 11).
10. **Pelacak status** (tabel: CP, status, tag, tanggal).
11. **Catatan perubahan** bertanggal, dan **glosarium** singkat.

---

## 3. Workflow checkpoint (CP)

### 3.1 Siklus satu CP

[CM] Satu CP dikerjakan dalam satu chat dan menghasilkan satu paket.

1. **Awal chat:** asisten membaca dokumen acuan, mengukur ruang lingkup CP, dan menyatakan **perkiraan ukuran** (baris efektif di luar tes, dokumen, skrip, dan data). Bila di atas sekitar 600 baris, asisten mengusulkan pemecahan.
2. **Keputusan pemilik** dikumpulkan di awal bila ada pilihan desain (mis. "cadangan dipilih lewat jendela Save bawaan browser"). Keputusan dicatat dengan alasan.
3. **Implementasi** oleh asisten, dalam batas aturan kode (bagian 7).
4. **Pemeriksaan di sandbox asisten:** format, lint, tes unit dan integrasi, dan bila memungkinkan uji sungguhan terhadap program yang berjalan (server diuji dari luar, browser sungguhan lewat otomasi).
5. **Pengiriman paket** (bagian 4) beserta laporan: ukuran sebenarnya dibanding perkiraan (dan kenapa selisih), jumlah tes, apa yang sudah diuji, dan apa yang BELUM diuji.
6. **Penerapan dan verifikasi oleh pemilik** di mesin targetnya, memakai skrip dan langkah manual.
7. **Temuan** dari verifikasi diperbaiki sebelum commit bila kecil, atau menjadi CP tambahan (`CPN.1`) bila sudah di-commit atau cukup besar.
8. **Commit, tag, push.** Pelacak status dan catatan perubahan diperbarui. Tanggal "selesai" di pelacak = tanggal commit masuk ke GitHub.
9. **Dokumen pengguna** yang terdampak (README, panduan) diperbarui di CP yang sama.

### 3.2 Penomoran dan perubahan rencana

- [CM] Nomor, nama, dan cakupan CP yang sudah dikunci tidak diubah. Masalah baru atau perubahan menjadi **CP tambahan** (`CP2.1`, `CP7.1`, `CP9.1`) dengan alasan tertulis.
- [CM] **CP yang belum dikerjakan fleksibel:** isi, urutan, pemecahan, penggabungan, atau pembatalan boleh berubah atas keputusan pemilik, dicatat di catatan perubahan beserta alasannya, dan statusnya diubah (`Diubah` atau `Dibatalkan`).
- [CM] **CP yang sudah selesai tidak ditulis ulang.** Koreksinya menjadi CP baru. Contoh: heartbeat jendela di CP9 bermasalah, diperbaiki di CP9.1.
- [CM] Perubahan terhadap aturan keamanan hanya dengan alasan dan risiko tertulis serta persetujuan eksplisit pemilik, tidak sebagai efek samping sebuah fitur.
- [CM] Penyimpangan dari cakupan dicatat terbuka. Contoh: `RELEASE-CHECKLIST.md` yang tercantum di CP7 sengaja tidak disertakan atas keputusan pemilik, dan alasannya ditulis di catatan penutup.
- [CM] Perbaikan bernomor kecil boleh dikerjakan **sebelum** CP berikutnya bila memengaruhi cara kerja berikutnya. CP7.1 dan CP7.2 (penyeragaman bahasa) dikerjakan sebelum CP8 supaya kode CP8 langsung memakai konvensi baru.

### 3.3 Ukuran CP

- [CM] Estimasi dinyatakan di awal chat. Bila hasil melebihi estimasi, asisten menyebut bagian mana dan kenapa. Bila lebih kecil, itu juga dilaporkan dan **tidak ditambah-tambah** agar mencapai angka.
- [CM] Batas pemecahan: efektif di atas sekitar 600 baris dipecah, dan tiap bagian tidak di bawah sekitar 250 baris. Contoh: CP13 (sekitar 650 baris) dipecah jadi CP13.1 dan CP13.2.
- [CM] Pekerjaan mekanis berjumlah besar (mis. penyeragaman bahasa, ribuan baris) boleh dipisah sendiri tanpa perubahan fitur.

### 3.4 "Selesai bila"

[CM] Kriteria yang bisa diperiksa dengan perintah atau langkah yang jelas, misalnya: "`cargo test` lulus", "satu byte file diubah terdeteksi dan ditolak", "klik dua kali membuka aplikasi tanpa terminal", "jumlah kanji 2136 (diuji)". Hindari kriteria seperti "tampilan bagus".

### 3.5 Versi dan tag

- [CM] Versi di manifes proyek naik tiap CP (`CP1 = 0.1.0`, CP7 = `1.0.0`, perbaikan = patch `1.0.1`, fitur = minor `1.1.0`, fase besar = major `2.0.0`, direncanakan untuk CP13.2).
- [CM] Tag `cpN` di setiap CP, ditambah `vX.Y.Z` untuk rilis (mis. `v1.0.0`).
- [CM] Commit dokumen yang bukan CP (mis. `Dokumen: ROADMAP-V2 ...`) tidak diberi tag.

---

## 4. Paket pengiriman dan `APPLY.md`

[CM] Asisten tidak menyuruh pemilik mengedit kode satu per satu. Setiap CP dikirim sebagai paket:

```
cm-cpN.zip
  cm-cpN/
    APPLY.md     baca dulu: cara menerapkan, daftar file, cara verifikasi, cara kembali
    project/     file yang ditambah atau diubah, struktur folder sama dengan proyek
cm-cpN.patch     patch git, file terpisah (opsional)
```

Cara menerapkan (ringkas): ekstrak zip, salin isi `project\` ke folder proyek (timpa), jalankan langkah verifikasi di `APPLY.md`, lalu `git add -A`, `git commit`, `git tag cpN`.

Cara kembali: `git reset --hard cp(N-1)` membuang perubahan yang **belum di-commit**.

[Saran] Setelah paket di-push, jangan memakai `reset --hard` lalu `push --force`. Pakai `git revert`, atau terbitkan CP tambahan. Tag ringan (lightweight) tidak ikut `git push --follow-tags`, jadi dorong tag dengan `git push origin cpN` (atau `git push --tags`).

[Saran] File yang **dihapus** oleh sebuah CP tidak ikut tersalin lewat "timpa". `APPLY.md` harus mendaftarkannya sebagai langkah `git rm` tersendiri.

Template `APPLY.md` ada di Lampiran A.

---

## 5. Git dan GitHub

### 5.1 Commit dan tag

- [CM] Satu baris, pola `CPn: deskripsi singkat` (Indonesia), mis. `CP12: generator hiragana, katakana, kanji`. Tanpa badan commit; rincian ada di catatan perubahan.
- [CM] Commit non-CP memakai awalan `Dokumen:`.
- [CM] Satu CP = satu commit, langsung di `main` (proyek dikerjakan satu orang).
- [CM] Tag memakai jenis **ringan** (`git tag cp7`) dan didorong satu per satu (`git push origin cp7`).
- **Tag ringan vs beranotasi** (diuji langsung pada repo percobaan, 2026-12-11):

  | | Ringan (`git tag cp1`) | Beranotasi (`git tag -a v0.2.0 -m "..."`) |
  |---|---|---|
  | Isi | hanya penunjuk ke commit | objek sendiri: pembuat, tanggal, pesan |
  | `git push` biasa | tidak ikut | tidak ikut |
  | `git push --follow-tags` | **tidak ikut** | **ikut** (bila commit-nya ikut terdorong) |
  | `git push origin NAMA` atau `git push --tags` | ikut | ikut |

  [Saran] Untuk rilis `vX.Y.Z` pakai tag beranotasi, dan atur sekali `git config --global push.followTags true` agar `git push` biasa ikut membawanya. Tag ringan tetap sah untuk penanda internal seperti `cpN`, asalkan didorong dengan `git push origin cpN`.
- [CM] Riwayat yang sudah di-push tidak ditulis ulang. Bila ada yang terlewat, dicatat apa adanya (contoh: checklist CP7 dihapus sebelum commit, tetapi tag `cp7` sudah menunjuk commit tanpa checklist, dan itu dituliskan).

### 5.2 `.gitignore` dan `.gitattributes`

- [CM] `.gitignore`: keluaran build (`/target`, `/dist`), semua jenis berkas rahasia atau sementara (`*.cmv`, `*.bak`, `*.tmp`, `*.lock`, `*.key`, `.env`), dengan **satu pengecualian yang dijelaskan** (fixture uji, `!/tests/fixtures/v1-vault.cmv`).
- [CM] `.gitattributes`: akhir baris per jenis berkas (`*.ps1 eol=crlf`, `*.rs`/`*.md eol=lf`), dan berkas biner ditandai (`*.woff2 binary`). Ini mencegah diff berisik karena CRLF/LF di Windows.
- [CM] Berkas rahasia tidak boleh masuk git. Selama pengembangan hanya data uji yang dipakai.
- [Saran] Pola dasar yang berlaku untuk hampir semua proyek: `__pycache__/`, `.venv/`, `node_modules/`, `output/`, `.env`, `.DS_Store`, `Thumbs.db`, folder editor (`.vscode/`, `.idea/`).

### 5.3 Folder kerja dan identitas

- [CM] Folder kerja tidak di dalam OneDrive/Documents/Desktop (mis. `C:\dev\<proyek>`), karena sinkronisasi memperlambat build dan mengunci berkas. Proyek tidak dikerjakan langsung di media hasil akhir (flashdisk).
- [CM] Identitas git diatur sekali (`git config --global user.name/email`) dan dijelaskan di panduan setup.
- [CM] Riwayat CM memuat dua identitas: commit awal memakai nama dan email dummy, lalu diganti dengan identitas GitHub pemilik; commit terbaru dan `git config --global` sudah memakai yang kedua. **Tidak perlu tindakan**: riwayat yang sudah di-push tidak ditulis ulang, dan dampaknya hanya kosmetik (GitHub mencocokkan commit ke akun lewat email, jadi commit berisi email dummy tidak dihitung ke akun).
- [Saran] Bila ingin satu nama tampil di `git log` dan `git shortlog` tanpa menulis ulang riwayat, tambahkan berkas `.mailmap` (format: `Nama Benar <email-benar> Nama Dummy <email-dummy>`). Ini hanya berlaku di git lokal, bukan di tampilan GitHub.
- [Saran] Untuk repo publik, pakai email `ID+USERNAME@users.noreply.github.com` (GitHub: Settings > Emails > *Keep my email addresses private*) agar email asli tidak tertulis permanen di riwayat commit.
- [Saran] Periksa identitas sebelum commit pertama di mesin atau folder baru: `git config user.name` dan `git config user.email`.

### 5.4 Branch, issue, dan pull request untuk proyek satu orang [Saran]

CM mengerjakan semuanya langsung di `main` tanpa branch, issue, atau PR, dan itu **sah** untuk proyek satu orang. Melihat diff di IDE (mis. VSCode) sudah memenuhi fungsi "meninjau perubahan". Yang tidak diberikan IDE:

| Fitur | Yang diberikan | Perlu untuk proyek satu orang? |
|---|---|---|
| Branch | `main` tetap utuh selagi eksperimen berlangsung; mudah dibuang | Hanya untuk eksperimen berisiko atau berhari-hari. Perubahan biasa langsung ke `main` |
| Pull request | CI berjalan **sebelum** kode masuk `main`; deskripsi dan diff tersimpan permanen; bisa di-revert satu klik | Opsional. Bernilai bila ada CI dan CP yang berisiko. Tanpa CI, manfaatnya kecil |
| Issue | Daftar tugas dan bug yang bisa dirujuk dari commit (`Fixes #3`) | Tidak perlu bila backlog sudah ada di ROADMAP. Pilih **satu** sumber kebenaran: ROADMAP atau Issues, jangan dua-duanya |

Aturan praktis:

- **Ringan dan Standar:** commit langsung ke `main`; branch hanya untuk eksperimen.
- **Ketat:** PR untuk CP yang menyentuh keamanan atau format data, dengan CI hijau sebagai syarat gabung.
- Bila memakai PR, gabungkan dengan *squash* supaya aturan "satu CP = satu commit" tetap terjaga, lalu buat tag di `main` setelah merge.
- Kalau kelak ada kontributor kedua, PR dan issue menjadi jauh lebih berguna; ubah aturan ini saat itu.

---

## 6. Verifikasi dan pengujian

### 6.1 Dua lapis

[CM] **Lapis 1, otomatis (tanpa mengetik):** format, lint, seluruh tes, pengecekan versi, uji perintah, uji server dari luar. **Lapis 2, manual:** langkah berlabel yang dikerjakan pemilik di mesin target dan dilaporkan satu per satu.

[CM] Pemilik melaporkan hasil per label, dan hasilnya masuk catatan perubahan. Contoh dari CM: "`verify-cp12.ps1` semua `[OK]` dua kali dan G1 sampai G9 serta C1 sampai C3 sesuai".

### 6.2 Skrip verifikasi per CP

- [CM] Satu skrip per CP (`scripts/verify-cpN.ps1`). Kepala skrip menjelaskan bagian-bagiannya dan cara menjalankan.
- [CM] Bagian dipisah: otomatis tanpa mengetik, pemeriksaan server atau aplikasi, langkah manual di jendela asli, lalu perintah di terminal.
- [CM] Fungsi bersama di `scripts/common.ps1`: `Report` (cetak `[OK]` atau `[GAGAL]` dan ingat hasilnya), `Step` (judul langkah manual), `Write-Record` (ringkasan akhir), `Capture` (jalankan program, kembalikan kode keluar dan teks), `Get-CargoVersion`, permintaan HTTP mentah, dan menjalankan server uji.
- [CM] Skrip tidak menulis nomor versi mati. Skrip membandingkan versi di manifes dengan versi program dan memakai batas bawah (`>= 1.5.0`), jadi naik versi tidak memecahkan skrip lama.
- [CM] Skrip hanya memakai data uji di folder TEMP, dengan password uji yang **dikarang pemilik di awal** dan tidak pernah ditulis di dalam skrip.
- [CM] Skrip lama tetap dijaga. Bila perilaku berubah (mis. batas tidak aktif jadi 2 menit), skrip yang terdampak disesuaikan dan dicatat.

### 6.3 Laporan jujur

[CM] Setiap paket menyebut dua daftar:

- **Diuji** (dan di mana): mis. "diuji di sandbox Linux: 162 tes unit dan 28 integrasi lulus, `fmt` bersih, `clippy -D warnings` bersih, Chromium sungguhan terhadap server".
- **BELUM diuji**: mis. "jendela Save/Open asli di Edge Windows, cabang `cfg(windows)`, dan skrip `.ps1` di Windows; itulah yang diverifikasi pemilik".

[CM] Hal yang bergantung pada mesin target (kode khusus OS, jendela, antivirus, browser tertentu) tidak boleh dinyatakan "teruji" hanya karena lulus di sandbox.

[CM] Peringatan lint yang sudah ada sebelumnya dan tidak diubah disebut apa adanya (contoh: satu peringatan `format_collect` yang muncul di versi `clippy` sandbox) agar tidak tampak seolah semuanya bersih. Versi alat di sandbox dan di mesin pemilik bisa berbeda.

### 6.4 Tes

- [CM] Tes unit di file terpisah di samping modulnya (`src/<modul>/tests.rs`), bukan di file kode utama.
- [CM] Tes integrasi di `tests/` dengan pembantu bersama (`tests/common/`), dan fixture data di `tests/fixtures/`.
- [CM] Tes untuk kasus buruk: file rusak, terpotong, penulisan terputus, input sangat panjang, Unicode, volume besar (1000 entri), satu byte diubah.
- [CM] Tes yang dilonggarkan wajib disertai alasan tertulis (contoh: pengecualian nama ruang XML SVG di tes "tanpa sumber eksternal").
- [CM] Tes bersifat spesifik pada keputusan: jumlah kanji tepat 2136, tanpa duplikat, rentang Unicode benar; kontras warna minimal 4,5:1 dihitung dari token CSS.

### 6.5 CI/CD [Saran]

**CI (Continuous Integration)** adalah mesin di server (di GitHub: *GitHub Actions*) yang otomatis menjalankan pemeriksaan proyek setiap kali ada push atau pull request, di komputer bersih milik GitHub, bukan di komputermu. Isinya perintah yang sama dengan lapis 1 (format, lint, tes). Hasilnya tanda centang hijau atau silang merah di samping commit dan di tab *Actions*.

**CD (Continuous Delivery/Deployment)** adalah kelanjutannya: setelah pemeriksaan lulus, hasil dibangun dan dikirim otomatis, misalnya membuat berkas `.exe` dan melampirkannya ke *GitHub Releases* saat tag `vX.Y.Z` dibuat.

Yang ditambahkan CI dibanding skrip lokal:

1. **Lingkungan bersih:** menangkap "jalan di komputerku" (berkas lupa di-commit, dependensi tak tercatat, versi bahasa lain).
2. **Tidak bisa lupa dijalankan.**
3. **Matriks:** beberapa versi bahasa atau OS sekaligus.
4. **Bukti terbuka:** lencana hijau di README.

Yang **tidak** digantikan CI: verifikasi manual di mesin target (jendela asli, font sistem, antivirus), yaitu lapis 2 (bagian 6.1).

Kapan perlu: tingkat Ringan opsional tapi murah (satu berkas); Standar dan Ketat dianjurkan.

Prinsip:

- CI memanggil perintah yang **sama** dengan lokal (`scripts/check.py`, `cargo ...`), supaya hanya ada satu definisi "lulus".
- Versi alat dikunci (mis. `requirements-dev.txt`) agar hasil CI sama dengan komputer sendiri.
- Izin minimal (`permissions: contents: read`) dan tanpa rahasia di workflow; pengujian memakai data uji.
- Versi *action* ditulis dengan tag mayor (`@v4`); mengunci ke SHA lebih aman, tetapi lebih repot.
- Biaya: repo publik gratis; repo privat punya kuota menit gratis per bulan (cek halaman billing GitHub untuk angka terkini). Runner Windows dan macOS memakai menit lebih banyak daripada Linux.
- Workflow yang baru ditulis **belum teruji** sampai berjalan di GitHub. Asisten dapat menulisnya dan memeriksa sintaks, tetapi tidak dapat menjalankannya di akunmu; kirim log langkah yang gagal ke asisten.

Pembagian peran: asisten menulis workflow, konfigurasi alat, dan skrip `check`; pemilik mengunggah (push) dan melihat hasilnya di tab *Actions*. CD ditambahkan bila ada artefak yang dibangun (`.exe`, paket, gambar kontainer): picu pada tag, lampirkan ke Releases, sertakan checksum.

Templat ada di Lampiran E.

---

## 7. Standar kode (netral bahasa)

Bagian 7.1 berlaku untuk bahasa apa pun. Perintah konkret per bahasa ada di 7.2.

### 7.1 Aturan

- [CM] Pemformat dan linter wajib bersih di setiap paket. Di CM (Rust): `cargo fmt --check` dan `cargo clippy --all-targets -- -D warnings`; bahasa lain: bagian 7.2.
- [CM] **Kode bersih, bukan "slop":** komentar menjelaskan alasan (bukan mengulang kode), tanpa kode mati atau duplikasi, nama yang tidak menyesatkan, visibilitas (`pub`) secukupnya.
- [CM] Kode sederhana: fitur lanjutan bahasa seminimal mungkin. Di CM (Rust): tanpa `unsafe` (`#![forbid(unsafe_code)]`) dan tanpa `async`. Padanan di bahasa lain: hindari `eval` dan refleksi dinamis, `any` di TypeScript, blok `unsafe` di C# dan Go, serta FFI atau `ctypes` tanpa alasan.
- [CM] Kebijakan fitur berbahaya (di CM: `unsafe`) bukan larangan permanen. Pengecualian diputuskan tertulis dan bersama: `forbid` diganti `deny`, `unsafe` hanya di satu modul terisolasi, tiap blok punya komentar `// SAFETY:`, dan bagian itu dilaporkan sebagai area risiko yang diuji di mesin pemilik.
- [CM] **Logika bisnis terpisah dari transport dan tampilan.** Modul seperti `vault`, `generator`, `clipboard` tidak tahu apa pun tentang HTTP atau JSON. `api` hanya menerjemahkan, dan JavaScript hanya menampilkan. Hasilnya, jendela atau antarmuka bisa diganti tanpa menulis ulang logika.
- [CM] Sisi browser memakai `textContent` dan DOM, tanpa `innerHTML`. CSP ketat dan tidak dilonggarkan kecuali satu arahan yang diputuskan tertulis.
- [CM] Pisahkan pustaka dari pintu masuk agar tes bisa memanggil logika. Di CM (Rust): `lib.rs` + `main.rs`. Padanan: Python paket `agje/` + `nirmana.py`; JavaScript modul + `bin/`; Go `internal/` + `cmd/`.
- [CM] Aturan lintas CP dicatat sebagai **aturan tambahan** bernomor di dokumen acuan fase terbaru, bukan diselipkan di komentar.
### 7.2 Peta alat per bahasa [Saran]

Nama perintah yang umum dipakai (dari pengetahuan umum saya, bukan dari repo CM; verifikasi sebelum dipakai karena alat dan opsi berubah). Tulis perintah yang dipilih di dokumen acuan proyek dan panggil dari satu skrip `check`.

| Bahasa | Format (cek) | Lint | Tes | Berkas kunci / audit | `.gitignore` umum |
|---|---|---|---|---|---|
| Rust [CM] | `cargo fmt --check` | `cargo clippy --all-targets -- -D warnings` | `cargo test` | `Cargo.lock` / `cargo audit` | `/target` |
| Python | `ruff format --check .` | `ruff check .` | `python -m unittest discover` atau `pytest` | `requirements*.txt` terkunci atau `uv.lock` / `pip-audit` | `__pycache__/`, `.venv/` |
| JavaScript / TypeScript | `prettier --check .` | `eslint .` (+ `tsc --noEmit`) | `npm test` (vitest, jest, atau `node --test`) | `package-lock.json` / `npm audit` | `node_modules/`, `dist/` |
| Go | `gofmt -l .` (keluaran kosong = bersih) | `go vet ./...` (+ `staticcheck`) | `go test ./...` | `go.sum` / `govulncheck ./...` | `/bin/` |
| Java / Kotlin | `./gradlew spotlessCheck` | `./gradlew check` (checkstyle, detekt) | `./gradlew test` | penguncian dependensi Gradle / OWASP dependency-check | `build/`, `.gradle/` |
| C# / .NET | `dotnet format --verify-no-changes` | `dotnet build -warnaserror` | `dotnet test` | `packages.lock.json` / `dotnet list package --vulnerable` | `bin/`, `obj/` |
| Dart / Flutter | `dart format --output=none --set-exit-if-changed .` | `dart analyze` | `dart test` atau `flutter test` | `pubspec.lock` / `dart pub outdated` | `.dart_tool/`, `build/` |
| Lua | `stylua --check .` | `luacheck .` | `busted` | rockspec / - | - |
| PHP | `php-cs-fixer fix --dry-run --diff` | `phpstan analyse` | `phpunit` | `composer.lock` / `composer audit` | `vendor/` |
| Ruby | `rubocop` | `rubocop` | `rspec` atau `rake test` | `Gemfile.lock` / `bundle audit` | `.bundle/` |
| C / C++ | `clang-format --dry-run -Werror` | `clang-tidy` atau `cppcheck` | `ctest` | manajer paket (vcpkg, conan) / - | `build/` |
| Shell | `shfmt -d .` | `shellcheck` | `bats` | - | - |

Catatan: satu skrip `check` yang memanggil keempat jenis perintah itu (format, lint, tes, konsistensi versi) lebih baik daripada mengingat perintahnya. Untuk proyek lintas OS, tulis skrip itu dalam bahasa proyek (Python atau Node) agar jalan di Windows, macOS, dan Linux; PowerShell hanya bila targetnya Windows saja.

### 7.3 Mana yang bergantung bahasa

| Netral bahasa (berlaku apa adanya) | Bergantung bahasa (sesuaikan per proyek) |
|---|---|
| Bagian 0-6 (kecuali perintah konkret), 8-11, siklus CP, `APPLY.md`, format commit dan tag, pelacak, catatan perubahan, laporan jujur, prinsip keamanan, konvensi bahasa dokumen | Perintah format/lint/tes (7.2), berkas kunci dan audit dependensi, `.gitignore` dan `.gitattributes` (Lampiran D), skrip `check`, templat CI (Lampiran E), padanan fitur berbahaya, struktur pustaka vs pintu masuk |

Menambah bahasa baru ke sebuah proyek:

1. Pilih lima perintah: format, lint, tes, berkas kunci, audit (7.2).
2. Tuliskan di dokumen acuan proyek (keputusan terkunci).
3. Buat skrip `check` dan sesuaikan templat CI (Lampiran E).
4. Tentukan padanan "fitur berbahaya" dan aturan pemisahan logika dari antarmuka.
5. Sisanya tidak berubah.

Proyek dengan lebih dari satu bahasa (mis. Rust dan Python): satu skrip `check` di akar yang memanggil perintah tiap bagian, dan satu job CI per bahasa.

---

## 8. Keamanan dan data

Berlaku penuh di tingkat Ketat. Untuk tingkat lain, ambil yang relevan.

- [CM] **Tidak membuat algoritma kripto sendiri**, hanya primitif standar dari pustaka mapan.
- [CM] Rahasia tidak lewat argumen perintah (tersimpan di riwayat shell). Selalu lewat prompt tersembunyi atau kolom UI.
- [CM] Rahasia tidak ditulis ke log, pesan error, atau file sementara.
- [CM] Tidak ada koneksi keluar. Server lokal hanya di `127.0.0.1`. Tidak ada telemetri, CDN, atau font/ikon dari internet (aset ikut dikemas).
- [CM] Server lokal: token sesi acak, pemeriksaan header Host dan Origin (melawan DNS rebinding dan CSRF), `Cache-Control: no-store`.
- [CM] Penyimpanan atomik (tulis file sementara, lalu rename) dan menyisakan `.bak`. Salinan migrasi (`vault.cmv.v1`) dibuat dengan `create_new` dan tidak pernah ditimpa.
- [CM] **Format data berversi:** versi di header, program menolak versi yang lebih baru dari yang dikenal, membuka semua versi lama, menulis versi terbaru, migrasi terjadi saat penyimpanan pertama (bukan saat hanya membuka). Tes memakai **fixture format lama** yang dibuat terpisah dari kode utama.
- [CM] Perubahan format wajib: versi baru, migrasi otomatis, tes fixture lama. Menambah bidang opsional dengan nilai bawaan (`#[serde(default)]`) boleh tanpa menaikkan versi, tetapi konsekuensinya (program lama menghapus bidang itu saat menyimpan) dicatat.
- [CM] **Model ancaman ditulis jujur:** apa yang dilindungi, dan apa yang tidak (komputer terinfeksi, orang mengintip layar, password lemah, flashdisk rusak tanpa backup). Batasan tiap fitur juga ditulis di dokumen pengguna dan `APPLY.md`.
- [CM] Fitur yang hanya meredam salah ketik (jeda setelah password salah) tidak diklaim sebagai pelindung dari serangan offline.
- [CM] Asisten yang menemukan masalah keamanan pada CP sebelumnya melaporkannya dan mengusulkan CP tambahan.
- [CM] **Asisten tidak pernah meminta** master password, isi vault, atau kredensial asli. Selama pengembangan semua uji memakai data uji dengan password karangan pemilik.

---

## 9. Dependensi dan aset pihak ketiga

- [CM] Daftar pustaka utama dikunci di dokumen acuan. **Dependensi baru** butuh alasan tertulis dan persetujuan pemilik. Banyak CP mencatat "tidak ada dependensi baru" sebagai hasil yang disengaja.
- [CM] Pustaka dibatasi fiturnya (`default-features = false`) dan versi dikunci lewat berkas kunci (`Cargo.lock`). Komentar di manifes menjelaskan **untuk apa** tiap dependensi per CP.
- [CM] Dependensi turunan baru disebut namanya di catatan perubahan.
- [CM] Perubahan konfigurasi build yang memengaruhi keamanan diukur dulu. Contoh: `opt-level` kecil membuat Argon2id sekitar 50% lebih lambat, yang berarti iterasi lebih sedikit pada waktu buka yang sama, jadi profil release tidak diubah tanpa mengukur ulang.
- [CM] **Aset pihak ketiga** (font, ikon, daftar data) punya dokumen asal-usul: sumber dan versi, lisensi (teks lisensi ikut dikemas bila perlu), alasan pilihan dengan angka ukuran, dan perintah untuk membuat ulang (`docs/FONTS.md`, `docs/ICONS.md`). Data turunan (mis. daftar kanji dari KANJIDIC2) dicatat sumbernya.
- [CM] Ukuran aset diukur dan diputuskan dengan angka. Contoh: kanji tidak di-embed di CP10 karena irisannya 5,4 MB, lalu di CP12 hanya 2136 kanji joyo yang di-embed (561 KB), dengan perbandingan opsi.

---

## 10. Bahasa dan gaya dokumen

Default [CM] (mulai CP7.1). Boleh diganti per proyek.

| Bagian | Bahasa |
|---|---|
| Nama file, folder, fungsi, variabel, nama tes, data uji, **komentar kode** (`.rs`, `.js`, `.html`, `.css`, `.toml`, `.ps1`, `.gitignore`) | Inggris, wajar (bukan terjemahan mentah) |
| Teks yang tampil dari program: pesan CLI, error, `--help`, halaman web, jawaban konfirmasi (`yes`) | Inggris |
| Isi dokumen `.md` dan `.txt` (README, `docs/`, README USB, `APPLY.md`) | Indonesia |
| Pesan dan petunjuk yang dicetak skrip, termasuk skrip pengujian | Indonesia |
| Nama file di `docs/` | Bebas |

- [CM] Skrip yang memeriksa teks keluaran program mencocokkan teks **Inggris** milik program, sedangkan pesan miliknya sendiri tetap Indonesia.
- [CM] Dokumen lama tidak ditulis ulang saat konvensi berubah. Kutipan lama di dalamnya mengacu ke versi lamanya.
- [CM] Gaya dokumen: tabel untuk keputusan dan indeks, bagian "Masalah umum" berformat gejala-penyebab-solusi, bagian "Konsep yang muncul" per CP (untuk pemilik yang belajar), istilah teknis dijelaskan dengan bahasa awam, glosarium singkat.
- [Saran] Catatan perubahan dan pelacak memakai tanggal absolut (CM menulis `2026-12-09`), bukan "kemarin" atau "bulan lalu".

---

## 11. Aturan untuk asisten AI

Gabungan `ROADMAP.md` bagian 11 dan `ROADMAP-V2.md` bagian 4, dengan penjelasan.

**Awal sesi**

1. Baca dokumen acuan proyek di awal sesi, dan patuhi nomor, cakupan, dan ukuran CP. [Saran] Bila dokumen itu belum ada, tawarkan membuatnya sebelum menulis kode (tingkat Standar ke atas).
2. Satu chat untuk satu CP. Nyatakan estimasi ukuran di awal; usulkan pemecahan bila efektif di atas sekitar 600 baris (tiap bagian tidak di bawah sekitar 250).
3. Bila ada pilihan desain yang berdampak, tanyakan ke pemilik, jangan memutuskan diam-diam. Catat keputusan dan alasannya.

**Saat bekerja**

4. Satu CP menghasilkan satu paket dengan `APPLY.md` (bagian 4).
5. Jaga kode sederhana, bersih, dan tanpa fitur yang tidak diminta. `fmt` dan `lint -D warnings` bersih di setiap paket. Tes unit di file terpisah.
6. Jangan menambah dependensi tanpa alasan tertulis dan persetujuan. Jangan mengubah profil build yang berdampak keamanan tanpa mengukur.
7. Perubahan format data wajib disertai versi, migrasi, dan tes fixture format lama.
8. Jelaskan istilah teknis dengan bahasa awam dan sertakan "konsep yang muncul" bila pemilik sedang belajar.
9. Jangan menulis ulang CP yang sudah selesai. Koreksi menjadi CP tambahan. Jangan menulis ulang riwayat git yang sudah di-push.

**Pelaporan**

10. Katakan dengan jujur apa yang sudah dan belum diuji, dan di mana. Jangan mengklaim "teruji" untuk hal yang bergantung pada mesin pemilik (termasuk workflow CI sebelum berjalan di GitHub).
11. Bila ukuran sebenarnya berbeda dari estimasi, sebut bagian mana dan kenapa. Jangan menambah-nambah kode agar mencapai angka.
12. Catat di catatan perubahan: keputusan, alasan, angka hasil ukur, dan temuan verifikasi.
13. Bila menemukan masalah keamanan pada CP sebelumnya, laporkan dan usulkan CP tambahan.

**Keamanan dan privasi**

14. **Jangan pernah meminta** master password, isi vault, token, atau kredensial asli. Pengujian memakai data uji yang dikarang pemilik.
15. Jangan memasukkan rahasia ke git, log, atau argumen perintah.

**Hal yang berubah antar proyek (isi di dokumen acuan proyek)**

16. Tingkat penerapan (bagian 1), bahasa kode dan dokumen (bagian 10), OS dan alat target, dan perintah format/lint/tes yang dipakai.

---

## 12. Pelajaran teknis dari lapangan

Daftar kejadian nyata di CM beserta pelajarannya. Berguna agar asisten tidak mengulang kesalahan yang sama.

| Kejadian | Pelajaran |
|---|---|
| Windows PowerShell 5.1 membaca skrip tanpa BOM sebagai ANSI, jadi karakter non-ASCII bisa rusak | Skrip `.ps1` ASCII saja; `verify-cp7-2.ps1` memeriksanya |
| PowerShell 5.1 membuang argumen kosong (`--service ""`) | Pakai bentuk `--service=` |
| Konfirmasi interaktif macet di dalam skrip, normal di luar | Kirim jawaban lewat pipa (`yes`/`no`); prompt password tetap dibaca dari konsol |
| Heartbeat 15 detik gagal saat jendela diminimalkan lama, karena browser memperlambat timer jendela tersembunyi | Jangan mengandalkan timer di halaman. Kirim pemberitahuan saat `pagehide` dengan `keepalive`, dan sediakan batas tidak aktif di server sebagai pengaman |
| `display: grid` menimpa atribut `hidden`, sehingga dua layar tampil bersamaan | Tambahkan `[hidden] { display: none !important; }` dan satu tes |
| Ikon diunduh paralel dengan daftar, daftar tidak digambar ulang saat ikon tiba belakangan | Gambar ulang setelah data async tiba; uji dengan data yang sengaja ditunda |
| Server mengirim berkas besar dengan `Transfer-Encoding: chunked` tanpa `Content-Length`, pemeriksaan skrip gagal | Periksa isi (penanda `wOF2`), bukan header yang tidak dijamin |
| Tes menghapus folder saat kunci berkas masih dipegang (Windows menolak) | Tes yang menyentuh berkas terkunci harus melepas kunci dulu |
| Profil browser pemilik menawarkan masuk otomatis di jendela sementara | Opsi profil bersih juga mematikan sinkronisasi dan ekstensi, diuji di langkah manual |
| Versi alat di sandbox dan di mesin pemilik berbeda (peringatan lint hanya muncul di salah satu) | Laporkan peringatan yang ada apa adanya |
| Konfigurasi build "lebih kecil" ternyata memperlemah keamanan (KDF lebih lambat berarti iterasi lebih sedikit) | Ukur dampak sebelum mengubah profil build |
| `.bak`, salinan lama, dan cadangan tetap memakai password lama setelah ganti password | Hal seperti ini ditulis di panduan pengguna, bukan dibiarkan jadi kejutan |
| Percobaan membuka file rusak dihitung sebagai password salah, sehingga jeda menunda password benar | Dicatat di panduan; temuan dari tes integrasi dimasukkan ke dokumentasi |
| Fitur dibuat dengan versi format tidak naik dan program lama menghapus bidang baru saat menyimpan | Konsekuensi diketahui dan diterima secara tertulis |

---

## 13. Celah dan saran penambahan [Saran]

Hal yang **tidak** ditemukan di repo CM. Semuanya opsional dan menjadi keputusan pemilik.

| Hal | Keadaan di CM | Saran |
|---|---|---|
| `LICENSE` | Tidak ada berkas lisensi (`Cargo.toml` memakai `publish = false`) | Bila repo publik, tambahkan lisensi (mis. MIT) atau nyatakan "semua hak dilindungi" dengan jelas |
| Branch dan pull request | Semua commit langsung di `main` | Tidak wajib untuk proyek satu orang; lihat bagian 5.4 untuk kapan berguna |
| CI (GitHub Actions) | Tidak ada. Verifikasi hanya skrip lokal dan manual | Lihat bagian 6.5 dan Lampiran E. Sudah diterapkan di Avatar Generator (CP3) |
| `CHANGELOG.md` | Riwayat ada di bagian catatan perubahan `ROADMAP-V2.md` (sangat rinci, sekitar 340 baris) | Tambahkan changelog ringkas (satu sampai tiga baris per versi) di akar repo dan biarkan catatan rinci di roadmap |
| Status di `README.md` | Satu paragraf "Status saat ini" yang sangat panjang berisi riwayat CP0 sampai CP13.1 | Ringkas jadi 3 sampai 5 baris (versi, status, tautan changelog) |
| Tag | Ringan (*lightweight*), 19 tag, didorong satu per satu | Bagian 5.1: tag beranotasi untuk rilis dan `push.followTags` |
| GitHub Releases | Tidak dipakai | Untuk `vX.Y.Z`, rilis dengan berkas hasil build dan checksum |
| `SECURITY.md` | Tidak ada | Bila repo publik dan menyimpan fitur keamanan: cara melaporkan kerentanan, dan ringkasan model ancaman |
| Pemindaian rahasia | Hanya `.gitignore` dan disiplin | Aktifkan *secret scanning* di GitHub dan/atau pemeriksa pra-commit |
| Dependabot atau audit dependensi | Tidak ada | `cargo audit` atau Dependabot, dengan pelaporan setiap kali dependensi berubah |
| Templat issue/PR | Tidak ada | Tidak perlu untuk proyek satu orang |

---

## 14. Penerapan ke proyek Avatar Generator: Japan Edition (CP3, v0.2.1) [Saran]

Tingkat: **Ringan**. Dokumen acuan: `docs/ROADMAP.md`. Keadaan setelah CP3 (paket sudah dikirim; belum diverifikasi pemilik dan CI belum pernah berjalan di GitHub):

| Hal | Keadaan |
|---|---|
| Dokumen acuan | `docs/ROADMAP.md`: keputusan terkunci, penyimpangan, aturan proyek, daftar CP1-CP3, backlog, pelacak, catatan perubahan |
| README | Status satu baris, lencana CI, tautan ke ROADMAP, CHANGELOG, GUIDELINES; bagian "Pengembangan" |
| `CHANGELOG.md` | Ada; versi program dicocokkan dengannya oleh `check.py` |
| Satu perintah check | `scripts/check.py` (format, lint, kompilasi, tes, versi, kebersihan git, render) |
| Lint dan format | `ruff` (konfigurasi di `pyproject.toml`, versi dikunci di `requirements-dev.txt`); 13 temuan diperbaiki dan 9 berkas diformat ulang |
| CI | `.github/workflows/ci.yml` (Ubuntu, Python 3.10 dan 3.12, `fonts-noto-cjk`); **belum teruji di GitHub** |
| Asal-usul data | `docs/DATA.md` dan `scripts/regenerate_kanji.py` (hasil identik dengan daftar yang tertanam) |
| Git | `.gitattributes`; commit `CPn: ...`; tag `vX.Y.Z` beranotasi (v0.1.0 di commit awal, v0.2.0, v0.2.1) |
| Konvensi bahasa | **Penyimpangan tercatat** di ROADMAP bagian 4: komentar, docstring, dan teks program berbahasa Indonesia; keputusan akhir ada pada pemilik |
| Laporan "diuji / belum diuji" | Di catatan perubahan ROADMAP dan `APPLY.md` paket CP3 |

Yang belum dikerjakan: memverifikasi hasil CI pertama, memutuskan bahasa kode, dan (opsional) PR untuk CP berisiko serta CD untuk membangun paket aplikasi saat tag dibuat.

---

## Lampiran A. Template `APPLY.md`

```markdown
# APPLY - CPn: <judul> (versi X.Y.Z)

## Ringkasan
<dua sampai lima kalimat: apa yang berubah dan kenapa>

## Ukuran
Perkiraan awal: <N> baris. Sebenarnya: <M> baris efektif di luar tes, dokumen, skrip, data.
<bila berbeda: bagian mana dan kenapa>

## File
Ditambah : <daftar>
Diubah   : <daftar>
Dihapus  : <daftar; jalankan git rm untuk ini>

## Cara menerapkan
1. Ekstrak zip.
2. Salin isi `project\` ke folder proyek (timpa bila ditanya).
3. Hapus file lama: `git rm --ignore-unmatch <file>`.
4. Jalankan verifikasi (di bawah).
5. `git add -A`, lalu `git status` untuk memeriksa isinya.
6. `git commit -m "CPn: <deskripsi>"`, `git tag cpN`, `git push`, `git push origin cpN`.

## Verifikasi
Otomatis: `<perintah skrip verify>` (semua baris harus [OK]).
Manual (laporkan hasil per label):
- A1: <langkah> -> <hasil yang diharapkan>
- A2: ...

## Sudah dan belum diuji
Sudah diuji di <lingkungan>: <daftar, termasuk jumlah tes>.
BELUM diuji: <daftar; ini yang diverifikasi pemilik>.

## Risiko dan catatan keamanan
<area berisiko, batasan fitur, hal yang perlu diperhatikan>

## Cara kembali
Sebelum commit: `git reset --hard cp(N-1)` (membuang perubahan yang belum di-commit).
Sesudah push: `git revert <commit>` atau CP tambahan. Jangan `push --force`.
```

## Lampiran B. Template entri CP di `ROADMAP`

```markdown
### CPn - <judul> (versi X.Y.Z, sekitar <N> baris)
- Isi: <fitur dan modul>
- Dependensi baru: <tidak ada | nama dan alasan>
- Konsep yang muncul: <untuk pemilik yang belajar>
- Selesai bila: <kriteria yang bisa diuji, satu per butir>
```

Entri pelacak status:

```markdown
| CP | Status | Tag git | Tanggal |
|---|---|---|---|
| CPn | Selesai (diverifikasi pemilik di <OS>) | cpN | YYYY-MM-DD (tanggal push) |
```

Entri catatan perubahan:

```markdown
- YYYY-MM-DD, CPn (versi X.Y.Z; cakupan CP tidak berubah): (1) <keputusan dan alasan, dengan angka hasil ukur> (2) ...
  Tidak ada perubahan dependensi, format data, atau profil release.
  Ukuran: sekitar <M> baris efektif (perkiraan <N>). Diuji di <lingkungan>: <tes, lint, uji sungguhan>.
  BELUM diuji: <daftar>; itulah yang diverifikasi pemilik.
- YYYY-MM-DD, verifikasi CPn: <hasil per label>; commit <hash>, tag `cpN`, sudah di-push.
  Temuan: <masalah dan perbaikannya, atau CP tambahan>.
```

## Lampiran C. Kerangka skrip verifikasi

Bahasa bebas; di CM berupa PowerShell, di Avatar Generator Python (`scripts/check.py`, lintas OS). Strukturnya:

```
# CPn - <apa yang diperiksa>
# Cara menjalankan: <perintah>
# Hanya memakai data uji di folder sementara. Password uji dikarang pemilik, tidak ada di skrip.
# Bagian 1: otomatis tanpa mengetik (format, lint, tes, versi, perintah)
# Bagian 2: pemeriksaan server atau aplikasi dari luar
# Bagian 3: langkah manual di jendela asli (label A1, A2, ...)
# Bagian 4: terminal

muat fungsi bersama (Report, Step, Capture, Write-Record)
pindah ke folder proyek

cetak petunjuk karang password uji SEKARANG

BAGIAN 1
  Report(format bersih)
  Report(lint bersih)
  Report(tes lulus)
  Report(versi manifes >= batas bawah, dibandingkan dengan versi program)
BAGIAN 2 ... BAGIAN 3 (Step "A1 ...") ...

Write-Record     # ringkasan di akhir
exit 1 bila ada [GAGAL]
```

## Lampiran D. Pola `.gitignore` dan `.gitattributes` dasar [Saran]

Tambahkan entri per bahasa dari kolom terakhir tabel 7.2.

```gitignore
# Hasil build dan keluaran
/target
/dist
output/

# Lingkungan dan cache
__pycache__/
*.pyc
.venv/
node_modules/

# Rahasia dan file sementara: jangan pernah di-commit
.env
*.key
*.tmp
*.bak

# OS dan editor
.DS_Store
Thumbs.db
.vscode/
.idea/

# Pengecualian harus dijelaskan, contoh:
# !/tests/fixtures/sample.bin
```

```gitattributes
* text=auto
*.ps1 text eol=crlf
*.md  text eol=lf
*.py  text eol=lf
*.png binary
*.woff2 binary
```

## Lampiran E. Templat CI (GitHub Actions) [Saran]

Simpan sebagai `.github/workflows/ci.yml`. Templat ini **belum teruji di GitHub** sampai dijalankan sekali; periksa tab *Actions* setelah push pertama dan kirim log bila ada yang gagal. Sintaks YAML Avatar Generator sudah diperiksa di sandbox, tetapi itu bukan jaminan berjalan.

### Python (dipakai di Avatar Generator)

```yaml
name: CI
on:
  push:
    branches: [main]
  pull_request:
permissions:
  contents: read
jobs:
  check:
    runs-on: ubuntu-latest
    strategy:
      fail-fast: false
      matrix:
        python: ["3.10", "3.12"]
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with:
          python-version: ${{ matrix.python }}
          cache: pip
          cache-dependency-path: |
            requirements.txt
            requirements-dev.txt
      - run: python -m pip install -r requirements.txt -r requirements-dev.txt
      - run: python scripts/check.py
```

### Rust (untuk Credential Manager, target Windows)

```yaml
name: CI
on:
  push:
    branches: [main]
  pull_request:
permissions:
  contents: read
jobs:
  check:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --check
      - run: cargo clippy --all-targets -- -D warnings
      - run: cargo test
```

Catatan untuk CM: toolchain `stable` bisa memunculkan peringatan `clippy` baru yang tidak ada di komputer pemilik (CM sudah pernah mengalami `format_collect`); kunci versinya di `rust-toolchain.toml` bila itu mengganggu. Tes yang menyentuh jendela, clipboard, atau kunci berkas bisa berperilaku berbeda di runner dan mungkin perlu ditandai `#[ignore]` untuk CI.

### Pola umum (bahasa lain)

`checkout` > pasang bahasa (dengan cache) > pasang dependensi > jalankan **satu** perintah `check`. Proyek multi-bahasa: satu job per bahasa.

### CD sederhana: rilis saat tag dibuat (opsional)

```yaml
name: Release
on:
  push:
    tags: ["v*"]
permissions:
  contents: write
jobs:
  release:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      # ... langkah membangun artefak ke folder dist/ (bergantung proyek) ...
      - name: Checksum
        run: cd dist && sha256sum * > SHA256.txt
      - name: Buat rilis
        env:
          GH_TOKEN: ${{ github.token }}
        run: gh release create "$GITHUB_REF_NAME" dist/* --generate-notes
```

Memakai `gh` yang sudah terpasang di runner, jadi tidak perlu *action* pihak ketiga.
