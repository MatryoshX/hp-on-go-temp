# Menyiapkan Windows 11

1. **Microsoft C++ Build Tools:** unduh dari https://visualstudio.microsoft.com/visual-cpp-build-tools/, pilih "Desktop development with C++".
2. **WebView2:** sudah bawaan Windows 11.
3. **Rust:** pasang dari https://rustup.rs (pilihan bawaan, MSVC). Bila sudah ada: `rustup update stable`. Minimal 1.92.
4. **Tauri CLI:** `cargo install tauri-cli --version "^2" --locked` (beberapa menit, sekali saja).
5. Cek: `rustc --version` dan `cargo tauri --version`.

| Gejala | Penyebab | Solusi |
|---|---|---|
| `link.exe not found` | C++ Build Tools belum ada | Ulangi langkah 1, buka terminal baru |
| `requires rustc 1.92` | Rust lama | `rustup update stable` |

## Konsep yang muncul

- **Tauri:** bagian Rust membuat jendela; isinya halaman HTML yang ditampilkan WebView2.
- **CSP:** daftar sumber yang boleh dimuat halaman. Di sini hanya file milik aplikasi sendiri.
- **Capabilities:** izin halaman untuk memanggil fungsi sistem. Saat ini kosong.
