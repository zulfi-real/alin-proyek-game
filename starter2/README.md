# Vector Valley · Sprint 2

Paket mandiri untuk Praktikum Aljabar Linear Bab 4. Ikuti [Jobsheet Bab 4](docs/JOBSHEET_BAB4_VECTOR_VALLEY.docx) untuk langkah pengujian, bukti, dan pengumpulan.

## Persiapan

Pasang Rust melalui [rustup.rs](https://rustup.rs/). Di Windows, ikuti petunjuk Rustup untuk memasang perangkat kompilasi MSVC. Jalankan perintah berikut.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```

## Kerjakan dan jalankan

Lengkapi tiga fungsi bertanda `todo!()` di `game_wasm/src/basis.rs`. Uji basis dan uji jembatan akan gagal sampai ketiga fungsi selesai dikerjakan. Dari folder utama paket, jalankan perintah berikut.

```sh
cd game_wasm
cargo test --locked
wasm-pack build --target web --out-dir ../public/pkg
cd ../server
cargo run --locked
```

Buka `http://localhost:3000`. Gunakan contoh akun uji berikut.

- Nama pengguna `uji-sprint02`
- Kata sandi `Vector-Uji-02!`

Akun dibuat saat login pertama dengan nama pengguna yang belum terdaftar. Jika nama itu sudah dipakai dengan kata sandi lain, pilih nama pengguna uji baru. Gunakan kata sandi yang sama saat login kembali.

Akun baru mulai di **Lantai 2 · Jembatan Vektor** pada `(32, 112)`. Gunakan WASD atau tombol panah untuk memungut item vektor dan mendekati jembatan dari tepi barat sungai, dekat `(176, 112)`. Gunakan akun yang ada jika jembatan masih tertutup. Jika sudah terbuka, buat akun uji baru.

Untuk bukti 3.2B, pilih C lalu D dan kirim koefisien yang salah. Ambil tangkapan layar pesan kesalahan dan pratinjau yang menunjukkan titik akhir meleset dari bendera `(4, 2)`. Kemudian kirim hasil perhitungan yang benar, seberangi jembatan, dan ambil bukti 3.2C dari tepi timur.

Setelah menyeberang, klik **Simpan ke SQLite** dan tunggu konfirmasi. Server membuat `server/game.db` saat pertama dijalankan. Untuk menguji persistensi, hentikan dan jalankan lagi server, muat ulang halaman, lalu login dengan akun yang sama. Ikuti ketentuan jobsheet untuk mengumpulkan database uji dan mengecualikan direktori build dari arsip.
