# Vector Valley - Starter Kit Aljabar Linear (Bab 3)

Proyek pembelajaran berbasis proyek (*Project-Based Learning*) menggunakan game RPG bergaya Game Boy Advance ($240 \times 160$ piksel) yang berjalan di peramban dengan **Rust + WebAssembly (WASM)** dan menggunakan **Axum + SQLite** di sisi server.

Mahasiswa bertugas mengimplementasikan fondasi matematika **Bab 3: Ruang Vektor Euclidean** (*Elementary Linear Algebra* - Howard Anton), memodifikasi mekanik game berbasis vektor, serta memperbarui skema basis data SQLite untuk menyimpan progres permainan.

| Atribut | Keterangan |
| :--- | :--- |
| **Mata Kuliah** | Aljabar Linear (Praktikum) / *Linear Algebra (Practicum)* |
| **Kode / SKS / Sifat** | `25TI2103` • 1 SKS • Wajib • Semester III (Kelompok: Multimedia) |
| **Bentuk & Metode** | Tutorial, Praktik • *Problem-Based Learning, Project-Based Learning* |
| **Media** | Luring atau daring (pengembangan lokal dengan Cargo dan `rust-analyzer`) |
| **Program Studi / Jurusan** | Sarjana Terapan (D4) Teknik Informatika - Teknik Komputer & Informatika |
| **Penyusun** | Muhammad Rizqi Sholahuddin |
| **Repositori Starter (GitHub)** | **[`kyeiki/25ti2103-alin`](https://github.com/kyeiki/25ti2103-alin.git)** (branch `main`) |
| **Pengumpulan & Penilaian** | **Microsoft Teams (Assignments - LMS Kampus)** |

---

## 1. Prasyarat dan Perangkat Lunak yang Diperlukan

Pasang perangkat lunak berikut sebelum mulai. Petunjuk untuk Windows, macOS, dan Linux tersedia di [panduan instalasi](docs/PANDUAN_INSTALASI.md).

### Perangkat Lunak Wajib
1. **C/C++ Build Tools** *(untuk menautkan program Rust dan mengompilasi SQLite dengan fitur `bundled`)*:
   - **Windows:** [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (centang beban kerja **"Desktop development with C++"**).
   - **macOS:** Xcode Command Line Tools (`xcode-select --install`).
   - **Linux (Ubuntu/Debian):** `sudo apt update && sudo apt install -y build-essential pkg-config curl`.
2. **Rust & Cargo:** Unduh melalui [rustup.rs](https://rustup.rs/) (`rustup-init.exe` di Windows, atau skrip `curl` di macOS/Linux).
3. **Target WebAssembly (`wasm32-unknown-unknown`):**
   ```bash
   rustup target add wasm32-unknown-unknown
   ```
4. **`wasm-pack`:** Unduh installer (`wasm-pack-init.exe` untuk Windows atau skrip `init.sh` untuk macOS dan Linux) dari [wasm-bindgen.github.io/wasm-pack/installer/](https://wasm-bindgen.github.io/wasm-pack/installer/), atau pasang melalui Cargo dengan perintah berikut.
   ```bash
   cargo install wasm-pack
   ```
5. **Git:** Unduh di [git-scm.com/downloads](https://git-scm.com/downloads) untuk `git clone https://github.com/kyeiki/25ti2103-alin.git` (pengumpulan tugas & penilaian dilakukan melalui **Microsoft Teams**, bukan GitHub Classroom).
6. **Peramban modern** (Chrome, Edge, Firefox, atau Safari) dan **koneksi internet saat kompilasi pertama** agar crate Rust dan `wasm-opt` dapat diunduh secara otomatis.

### Disarankan / Opsional
- **Visual Studio Code** ([code.visualstudio.com](https://code.visualstudio.com/)) + ekstensi **`rust-analyzer`** (untuk pelengkapan otomatis dan pemeriksaan kesalahan pada kode Rust).
- **DB Browser for SQLite** ([sqlitebrowser.org/dl](https://sqlitebrowser.org/dl/)) atau ekstensi **SQLite Viewer** di VS Code untuk memeriksa isi berkas `server/game.db`.
- SQLite dikompilasi bersama server melalui fitur `bundled` di `server/Cargo.toml`. Node.js tidak diperlukan.

---

## 2. Struktur Proyek

```text
25ti2103-alin/
├── migrations/
│   └── 01_init.sql           # Skema SQLite awal (buat 02_xxx.sql untuk pembaruan)
├── game_wasm/
│   ├── Cargo.toml
│   └── src/
│       ├── linalg.rs         # [AREA KERJA UTAMA] Implementasi dan uji unit Bab 3
│       └── lib.rs            # Engine GBA 240x160 (boleh dimodifikasi untuk tantangan)
├── server/
│   ├── Cargo.toml
│   └── src/
│       └── main.rs           # Backend Axum + koneksi SQLite (game.db)
├── public/
│   └── index.html            # Tampilan GBA responsif (Laptop & HP)
└── docs/
    ├── PANDUAN_INSTALASI.md           # Panduan instalasi (Windows, macOS, Linux)
    └── JOBSHEET_BAB3_VECTOR_VALLEY.docx  # Lembar kerja mahasiswa (kode, tangkapan layar, dan analisis)
```

---

## 3. Alur Kerja & Cara Menjalankan

### Langkah 0: Klon Starter Kit dari GitHub

```bash
git clone https://github.com/kyeiki/25ti2103-alin.git
cd 25ti2103-alin
```

### Langkah 1: Implementasikan dan Uji Fungsi Vektor (`cargo test`)

Buka `game_wasm/src/linalg.rs` dan lengkapi seluruh fungsi bertanda `todo!()`. Jalankan perintah berikut untuk menguji implementasimu.

```bash
cd game_wasm
cargo test
```

Pastikan seluruh uji unit berstatus **`ok`** sebelum melanjutkan.

### Langkah 2: Kompilasi ke WebAssembly

Kompilasi kode Rust ke folder `public/pkg`:

```bash
wasm-pack build --target web --out-dir ../public/pkg
```

*(Ulangi perintah ini setiap kali kamu mengubah kode di dalam folder `game_wasm/`).*

### Langkah 3: Jalankan Server dengan SQLite

```bash
cd ../server
cargo run
```

Buka **`http://localhost:3000`** di peramban laptop. Untuk mencoba tombol arah virtual di ponsel, akses alamat IP lokal laptop dari jaringan Wi-Fi yang sama.

Isi nama pengguna dan kata sandi akun uji, misalnya `uji-vector` dan `Vector-Uji-2026!`. Kedua kolom wajib diisi. SQLite menyimpan hash kata sandi yang dihasilkan dengan Argon2id. Klik **Simpan ke SQLite**, nyalakan ulang server, lalu login kembali dengan kredensial yang sama untuk memulai sesi baru dan memuat posisi terakhir.

---

## 4. Daftar Tugas Wajib (Sprint 1 - Bab 3)

### Bagian A: Implementasi Vektor (`game_wasm/src/linalg.rs`)

Lengkapi enam fungsi berikut sesuai materi Bab 3 buku Howard Anton:

1. `Vec2::dot` - Menghitung hasil kali titik (*dot product*) $\mathbf{u} \cdot \mathbf{v}$.
2. `Vec2::norm` - Menghitung norma Euclidean $\|\mathbf{v}\|$.
3. `Vec2::normalize` - Menghasilkan vektor satuan $\frac{\mathbf{v}}{\|\mathbf{v}\|}$ (kembalikan `(0, 0)` jika norma vektor $< 10^{-6}$).
4. `Vec2::project_onto` - Menghitung proyeksi ortogonal $\text{proj}_{\mathbf{a}}\mathbf{u} = \frac{\mathbf{u} \cdot \mathbf{a}}{\|\mathbf{a}\|^2}\mathbf{a}$.
5. `Vec2::slide_along_wall` - Menghitung vektor kecepatan sejajar dinding dengan mengurangi komponen yang sejajar dengan vektor normal dinding ($\mathbf{v} - \text{proj}_{\mathbf{n}}\mathbf{v}$).
6. `trainer_can_see` - Menentukan apakah pemain berada dalam jangkauan dan sudut pandang Trainer. Gunakan norma vektor untuk jarak dan hasil kali titik untuk memperoleh $\cos\theta$.

Di lantai es (tile 2), pemain mempertahankan kecepatan saat tombol arah dilepas. Saat tombol arah ditekan, kecepatan diinterpolasi menuju nilai target.

### Bagian B: Pembaruan Skema SQLite (`migrations/` & `server/`)

1. Buat berkas migrasi baru `migrations/02_add_stats.sql` untuk menambahkan minimal **1 kolom baru** di tabel `player_saves` (contoh: `spotted_count INTEGER DEFAULT 0` untuk mencatat berapa kali pemain terdeteksi oleh Trainer, atau `distance_walked REAL DEFAULT 0.0`).
2. Perbarui `server/src/main.rs` dan `public/index.html` agar nilai kolom baru ikut disimpan saat tombol **Simpan ke SQLite** ditekan dan dimuat kembali saat pengguna login kembali.

---

## 5. Tantangan Modifikasi Vektor (Pilih Minimal 1)

Modifikasi `game_wasm/src/lib.rs` (dan/atau `public/index.html`) dengan menambahkan minimal **satu** fitur gameplay baru berbasis konsep vektor:

* **Opsi 1 - Wind Zone / Arus Sungai:** Tambahkan *tile* baru (`3`) pada `MAP` yang memberikan vektor gaya dorong konstan $\mathbf{w} = (w_x, w_y)$ ke kecepatan pemain setiap frame.
* **Opsi 2 - NPC Trainer Patroli:** Buat NPC Trainer bergerak bolak-balik antara dua posisi $\mathbf{p}_1$ dan $\mathbf{p}_2$, lalu perbarui `trainer_dir` secara dinamis mengikuti vektor satuan arah geraknya.
* **Opsi 3 - Custom Map & Obstacle:** Rancang ulang `MAP` menjadi puzzle lantai es (momentum dan interpolasi kecepatan) yang memuat rintangan dinding (proyeksi ortogonal) dan minimal dua NPC Trainer yang memiliki sudut pandang berbeda.
* **Opsi 4 - Visualisasi Vektor / Sprite AI (Bonus):** Ganti kotak warna dengan *spritesheet* 16×16 yang dibuat dengan AI, atau gambar garis vektor arah hadap Trainer langsung di *framebuffer*.

---

## 6. Rubrik Penilaian (Microsoft Teams)

Penilaian dilakukan melalui **Microsoft Teams (Assignments)** berdasarkan 4 komponen berikut:

| Kriteria | Bobot | Indikator Penilaian |
| --- | --- | --- |
| **Kebenaran Matematika (`linalg.rs`)** | **40%** | Seluruh uji unit lulus saat `cargo test` dijalankan dengan kode pengujian asli. Rumus sesuai dengan Bab 3 buku Howard Anton. |
| **Fungsionalitas Game (WASM)** | **20%** | Game berhasil dikompilasi ke WASM, karakter bergerak mulus dan meluncur di lantai es, serta tanda `!` muncul saat Trainer mendeteksi pemain. |
| **Pembaruan dan Persistensi SQLite** | **20%** | Berkas migrasi baru valid. Hash kata sandi dan nilai kolom baru tersimpan di `game.db`. Progres dapat dimuat setelah server dinyalakan ulang dan pengguna login kembali. |
| **Modifikasi Kreatif Berbasis Vektor** | **20%** | Minimal satu modifikasi berfungsi dan konsep vektornya dijelaskan di `README.md` serta lembar kerja mahasiswa. |

---

## 7. Ketentuan Pengumpulan (Microsoft Teams)

Pengumpulan dan penilaian tugas dilakukan melalui **Microsoft Teams (tab Assignments)** *(tidak menggunakan GitHub Classroom ataupun Pull Request ke repositori kelas)*.

Unggah hasil pekerjaanmu pada penugasan di **Microsoft Teams** dengan menyertakan:

1. **Arsip proyek kode sumber** (`.zip` berisi `game_wasm/`, `server/`, `public/`, `migrations/`, dan `README.md`). **Kecualikan folder `game_wasm/target/` dan `server/target/`** agar arsip lebih kecil. *(Opsional: kamu boleh mencantumkan tautan repositori GitHub pribadimu di catatan pengumpulan MS Teams atau Jobsheet jika menyimpan arsip kode di GitHub.)*
2. **Berkas `server/game.db`** hasil pengujianmu sendiri di dalam paket pengumpulan (berisi minimal satu akun dengan nama atau NIM-mu, serta kolom baru hasil migrasi SQLite). *(Catatan: apabila kamu juga meng-commit ke Git pribadi, file `.db` ada di `.gitignore`, sehingga perlu ditambahkan eksplisit dengan `git add -f server/game.db`.)*
3. **Penjelasan singkat (3-5 kalimat)** di bagian bawah `README.md` (dan pada Isian 5.1 di Jobsheet) mengenai **modifikasi vektor** yang kamu buat.
4. **Berkas [`docs/JOBSHEET_BAB3_VECTOR_VALLEY.docx`](docs/JOBSHEET_BAB3_VECTOR_VALLEY.docx)** yang telah diisi lengkap (potongan kode, tangkapan layar yang menunjukkan terminal, peramban, dan isi `game.db`, serta jawaban analisis).

---

## 8. Penjelasan Modifikasi Vektor Kelompok

### Opsi 1 - Wind Zone / Arus Sungai

Kami mengerjakan Opsi 1 (Wind Zone): tile sungai (nilai 3) pada `MAP` menambahkan vektor gaya konstan `w = (0, 0,7)` ke kecepatan pemain setiap frame sehingga kecepatan akhirnya `v = u + w` (penjumlahan vektor, Bab 3.1) memakai `Vec2::add`. Tile sungai digambar berwarna biru dengan panah searah `w`, sedangkan tabrakan dinding tetap memakai proyeksi ortogonal `v − proj_n(v)` sehingga pemain yang terdorong ke tembok meluncur mulus. Menurut rumus, pemain yang diam di sungai hanyut ke bawah 0,7 piksel/frame, searah arus lajunya 1,5 + 0,7 = 2,2 piksel/frame, dan melawan arus hanya 1,5 − 0,7 = 0,8 piksel/frame, yang dapat diamati langsung di browser.

### Opsi 2 - NPC Trainer Patroli

Pada modifikasi Opsi 2, NPC Trainer dibuat berpatroli bolak-balik secara otomatis antara titik `p₁ = (176, 64)` dan `p₂ = (176, 112)` dengan kecepatan tetap 0,6 piksel per *update*. Setiap *frame*, program menghitung vektor selisih `d = p_target − p_trainer` (`Vec2::sub`) beserta panjangnya `‖d‖` (`Vec2::norm`), lalu menormalisasinya menjadi vektor satuan `d̂ = d / ‖d‖` (`Vec2::normalize`) untuk menggeser posisi Trainer dan memperbarui vektor arah hadap `trainer_dir` secara dinamis. Ketika jarak sisa `‖d‖ ≤ 0,6`, posisi Trainer ditempatkan tepat di titik tujuan agar tidak terjadi *overshoot* dan target patroli dibalik ke titik lawannya, kemudian deteksi `trainer_can_see` (berbasis norma dan hasil kali titik Bab 3.2) dievaluasi ulang mengikuti posisi dan arah hadap terbaru. Pengujian unit `test_trainer_patrol_and_los_update` pada `game_wasm/src/lib.rs` membuktikan Trainer bergerak menuju `P1`, berhenti tepat di titik tujuan tanpa *overshoot*, berbalik arah menuju `P2`, serta mendeteksi pemain secara akurat saat berada di dalam sudut pandang patrolinya.

### Opsi 3 - Custom Map & Obstacle

Untuk bagian 3, kami merancang ulang `MAP` menjadi arena lantai es berukuran 6×5 petak (`tile 2`). Di es, kecepatan tidak dinolkan saat tombol dilepas dan hanya diinterpolasi menuju target `v ← v + 0,1(t − v)`, sehingga pemain meluncur dengan momentum. Saat menabrak pilar, komponen kecepatan searah normal dibuang lewat `v_slide = v − proj_n(v)`, sehingga pemain meluncur menyusuri sisi pilar tanpa menembusnya. Pada pengujian, kecepatan pemain tetap ±1,4 piksel setelah tombol dilepas, dan saat menabrak pilar kecepatan horizontalnya menjadi 0 sementara kecepatan vertikal ±1,0 tetap berlanjut.
