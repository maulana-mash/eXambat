<p align="center">
  <a href="https://github.com/maulana-mash/eXambat">
    <img src="desktop/src-tauri/icons/icon.png" alt="Logo eXambat" width="140" />
  </a>
</p>

<h1 align="center">eXambat</h1>

<p align="center">
  <strong>Konsol Pengawas Ujian Windows &amp; Peramban Ujian Terkunci Android dalam Satu Monorepo</strong><br />
  Suite pengawasan ujian ruang kelas berbasis jaringan lokal (LAN) yang menyatukan peramban guru native Windows (Rust + Tauri v2) dan aplikasi ujian terkunci Android (Kotlin + Rust JNI) tanpa bergantung pada server cloud eksternal.
</p>

<p align="center">
  <a href="https://github.com/maulana-mash/eXambat/releases/latest">
    <img src="https://img.shields.io/badge/RILIS-UNDUH%20TERBARU-18181b?style=for-the-badge&labelColor=333333" alt="Unduh Rilis Terbaru" />
  </a>
  <img src="https://img.shields.io/badge/ARSITEKTUR-MONOREPO-18181b?style=for-the-badge&labelColor=333333" alt="Monorepo" />
  <img src="https://img.shields.io/badge/DESKTOP-RUST%20%2B%20TAURI%20v2-18181b?style=for-the-badge&logo=tauri&logoColor=white&labelColor=333333" alt="Tauri v2" />
  <img src="https://img.shields.io/badge/MOBILE-ANDROID%20KOTLIN%20%2B%20JNI-18181b?style=for-the-badge&logo=android&logoColor=white&labelColor=333333" alt="Android Kotlin" />
  <img src="https://img.shields.io/badge/LISENSI-MIT-18181b?style=for-the-badge&labelColor=333333" alt="Lisensi MIT" />
</p>

<p align="center">
  <a href="#unduh-rilis-siap-pakai">Unduh</a> &bull;
  <a href="#pratinjau-antarmuka">Pratinjau</a> &bull;
  <a href="#fitur-utama">Fitur Utama</a> &bull;
  <a href="#arsitektur--tech-stack">Arsitektur</a> &bull;
  <a href="#struktur-monorepo">Struktur</a> &bull;
  <a href="#kompilasi-dari-kode-sumber">Kompilasi</a> &bull;
  <a href="#lisensi">Lisensi</a>
</p>

---

## Unduh Rilis Siap Pakai

File binary siap pakai tersedia pada halaman [GitHub Releases](https://github.com/maulana-mash/eXambat/releases/latest):

| Platform | Berkas Rilis | Kegunaan |
|---|---|---|
| **Windows 10/11 (x64)** | `eXambat.exe` | Konsol Browser & Pengawas Ujian Guru (portabel, langsung jalan dengan WebView2 bawaan) |
| **Android (API 24 / Android 7.0+)** | `eXambat.apk` | Peramban Ujian Terkunci untuk perangkat siswa (`arm64-v8a`, `armeabi-v7a`, `x86_64`) |

---

## Pratinjau Antarmuka

<p align="center">
  <img src="assets/screenshots/desktop-proctor.png" alt="Pratinjau Konsol Guru eXambat di Windows" width="840" />
</p>

<p align="center">
  <sub>Konsol Browser dan Pengawas Guru eXambat: akses cepat layanan kuis, manajemen sesi QR LAN (port 8787), dan panel pantau siswa.</sub>
</p>

---

## Fitur Utama

1. **Peramban Guru Frameless 1-Baris & Panel Tab Vertikal Kiri:**
   - Bilah atas tunggal (`44px`) menyatukan tombol merek **eXambat** (sekaligus toggle panel tab kiri `216px` <-> `54px` *icon rail*), navigasi alamat, grup aksi ringkas **Jadikan Link Ujian** + toggle panel pengawas kanan, menu cepat mengambang (`⋮`), serta kontrol jendela Windows 11 sehingga halaman soal tampil penuh hingga puncak layar.
   - Daftar tab berjejer vertikal di sisi kiri untuk pindah tab lebih cepat, dilengkapi halaman internal `cbt://history` dan `cbt://settings` serta isolasi tab eksternal agar Google Forms terautentikasi terbuka mulus tanpa galat *Loading issue*.
2. **Tema Gelap Global (Termasuk Mode Gelap Web Otomatis):**
   - Mendukung tema Terang (*Warm Ivory*) dan Gelap (*Obsidian Charcoal*) yang tersinkronisasi penuh ke jendela utama dan menu mengambang.
   - Dilengkapi opsi **Mode Gelap Situs Web (Force Dark Web)** berbasis WebView2 CDP sehingga halaman terang seperti Google Drive dan Google Forms otomatis menyesuaikan tema gelap saat Dark Mode aktif.
3. **Siaran Sesi QR Lokal (LAN & Hotspot) & Pantau Siswa Real-Time:**
   - Guru membuka Google Forms, Google Drive, Quizizz/Wayground, atau Kahoot langsung di peramban, menekan ikon **Jadikan Link Ujian**, lalu menyiarkan QR Sesi melalui server lokal port `8787`.
   - Mode **Proyektor QR Sesi** menampilkan QR berlatar kontras tinggi untuk pemindaian jarak jauh, lengkap dengan cadangan **PIN Keluar Offline** saat siswa memakai kuota seluler.
   - Panel **Pantau Siswa** mencatat daftar peserta aktif (*live roster*), status pengerjaan, peringatan pelanggaran saat siswa meninggalkan layar ujian, serta persetujuan keluar satu klik.
4. **Peramban Ujian Terkunci Android & Deteksi Google Forms Multi-Tahap:**
   - Aplikasi Android ringan (`minSdk 24`, `targetSdk 35`) dengan pemindai QR CameraX, kontrol senter & jeda kamera, formulir identitas siswa, blokir salin/tangkapan layar (`FLAG_SECURE`), penguncian layar ujian, serta alarm pelanggaran latar depan.
   - Deteksi kirim akhir cerdas berbasis verifikasi struktur DOM + *debounce*: aman untuk **Google Forms bertahap** (Identitas -> Pilihan Ganda -> Essay -> Kirim) tanpa salah mengira tombol *"Berikutnya"* sebagai tombol kirim akhir, mendukung pesan konfirmasi kustom guru, mode nilai disimpan guru (tanpa *"Lihat skor"*), serta status *"Anda sudah menanggapi"*.
5. **Mesin Inti Rust Terpadu:**
   - Logika protokol sesi, validasi token/PIN, filter navigasi anti-curang, dan komunikasi WebSocket LAN dikelola terpusat di crate `cbt-core` lalu digunakan bersama oleh Desktop Windows dan Android melalui JNI (`cbt-android-jni`).

---

## Arsitektur & Tech Stack

```mermaid
flowchart LR
    G["Konsol Guru (Windows)<br/>Tauri v2 + Vite + TypeScript"] -->|Server LAN HTTP/WS :8787<br/>QR Sesi & PIN| S["Peramban Siswa (Android)<br/>Kotlin + CameraX + WebView"]
    G --> C["crates/cbt-core<br/>Protokol & Engine Sesi (Rust)"]
    S --> J["crates/cbt-android-jni<br/>Bridge JNI (Rust)"]
    J --> C
```

| Komponen | Teknologi Utama | Peran |
|---|---|---|
| **Engine Inti** | Rust 2024 Workspace (`crates/cbt-core`) | Protokol sesi LAN, validasi PIN/QR, filter navigasi, dan manajemen roster |
| **Bridge Android** | Rust JNI (`crates/cbt-android-jni`) | Antarmuka native Rust untuk aplikasi Android (`arm64-v8a`, `armeabi-v7a`, `x86_64`) |
| **Konsol Guru** | Tauri v2, WebView2, Vite 6, TypeScript | Peramban frameless tab vertikal Windows + sidebar pengawas |
| **Aplikasi Siswa** | Kotlin, Android SDK 24-35, CameraX, ML Kit | Pemindai QR, peramban ujian terkunci, dan observer DOM kuis |

---

## Struktur Monorepo

```text
eXambat/
├── Cargo.toml                 # Workspace Rust (cbt-core, cbt-android-jni, desktop)
├── crates/
│   ├── cbt-core/              # Protokol inti, server sesi LAN, dan logika proctoring
│   └── cbt-android-jni/       # Jembatan JNI Rust untuk klien Android
├── desktop/                   # Konsol Guru Windows (Vite + TypeScript + Tauri v2)
│   ├── src/
│   └── src-tauri/
├── android/                   # Aplikasi Peramban Ujian Siswa (Kotlin + Gradle)
├── assets/screenshots/        # Tangkapan layar dokumentasi
└── DESIGN.md                  # Spesifikasi sistem desain Charcoal-Terracotta
```

---

## Kompilasi dari Kode Sumber

### Prasyarat
- **Desktop Windows:** Rust toolchain terbaru, Node.js 20+, dan WebView2 Runtime (bawaan Windows 11).
- **Android:** JDK 17+, Android SDK (API 35), Android NDK, serta target Rust Android (`aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`).

### 1. Konsol Guru (Windows Desktop)
```powershell
git clone https://github.com/maulana-mash/eXambat.git
cd eXambat\desktop
npm.cmd install
npm.cmd run tauri dev      # Mode pengembangan
npm.cmd run tauri build    # Kompilasi binary rilis Windows (.exe)
```

### 2. Aplikasi Siswa (Android + Rust JNI)
Pastikan `android/local.properties` dan konfigurasi linker NDK pada `.cargo/config.toml` telah mengarah ke jalur Android SDK/NDK di komputer Anda:
```powershell
# 1. Kompilasi pustaka native Rust JNI lalu salin ke android/app/src/main/jniLibs/
cargo build -p cbt-android-jni --release --target aarch64-linux-android
cargo build -p cbt-android-jni --release --target armv7-linux-androideabi
cargo build -p cbt-android-jni --release --target x86_64-linux-android

# 2. Rakit APK rilis Android
cd android
.\gradlew.bat assembleRelease
```

---

## Lisensi

Proyek ini dirilis di bawah lisensi **MIT**.
