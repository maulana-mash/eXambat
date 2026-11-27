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
  <a href="#pratinjau-antarmuka">Pratinjau</a> &bull;
  <a href="#fitur-utama">Fitur Utama</a> &bull;
  <a href="#arsitektur--tech-stack">Arsitektur</a> &bull;
  <a href="#struktur-monorepo">Struktur</a> &bull;
  <a href="#kompilasi-dari-kode-sumber">Kompilasi</a> &bull;
  <a href="#lisensi">Lisensi</a>
</p>

---

## Pratinjau Antarmuka

<p align="center">
  <img src="assets/screenshots/desktop-proctor.png" alt="Pratinjau Konsol Guru eXambat di Windows" width="840" />
</p>

<p align="center">
  <sub>Tampilan Konsol Browser dan Pengawas Guru eXambat: akses cepat layanan kuis, manajemen sesi QR LAN (port 8787), dan panel pantau siswa.</sub>
</p>

---

## Fitur Utama

1. **Siaran Sesi QR Lokal (LAN & Hotspot):**
   - Guru membuka Google Forms, Google Drive, Quizizz/Wayground, atau Kahoot langsung di peramban kiri, menekan **Jadikan Link Ujian**, lalu menyiarkan QR Sesi melalui server lokal port `8787`.
   - Mode **Proyektor QR Sesi** menampilkan QR berlatar kontras tinggi agar mudah dipindai siswa dari bangku belakang, lengkap dengan cadangan PIN Keluar offline saat siswa menggunakan kuota seluler.
2. **Pemantauan Siswa & Alarm Pelanggaran Real-Time:**
   - Panel **Pantau Siswa** mencatat daftar peserta aktif (*live roster*), peringatan saat siswa mencoba keluar dari layar ujian, serta persetujuan keluar resmi satu klik dari guru.
3. **Peramban Ujian Terkunci Android (Klien Siswa):**
   - Aplikasi Android ringan (`minSdk 24`, `targetSdk 35`) dengan pemindai QR CameraX, tombol senter dan jeda kamera hemat baterai, formulir identitas siswa, penguncian layar ujian (*Exam Lock*), serta alarm pelanggaran latar depan.
4. **Peramban Guru Multi-Tab Produktif:**
   - Dilengkapi strip tab proporsional, *Bookmark Bar*, halaman internal `cbt://history` dan `cbt://settings`, pemulihan cache situs tanpa memutus login Google, serta sinkronisasi tema Terang (*Warm Ivory*) dan Gelap (*Obsidian Charcoal*).
5. **Mesin Inti Rust Terpadu:**
   - Logika protokol sesi, validasi token, dan komunikasi jaringan lokal dikelola terpusat di crate `cbt-core` lalu digunakan bersama oleh aplikasi Desktop Windows dan Android melalui JNI (`cbt-android-jni`).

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
| **Engine Inti** | Rust 2024 Workspace (`crates/cbt-core`) | Protokol sesi LAN, validasi PIN/QR, dan manajemen roster |
| **Bridge Android** | Rust JNI (`crates/cbt-android-jni`) | Antarmuka native Rust untuk aplikasi Android |
| **Konsol Guru** | Tauri v2, WebView2, Vite 6, TypeScript | Peramban multi-tab Windows + sidebar pengawas |
| **Aplikasi Siswa** | Kotlin, Android SDK 24–35, CameraX | Pemindai QR & peramban ujian terkunci |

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

### 2. Aplikasi Siswa (Android)
Pastikan `android/local.properties` dan konfigurasi linker NDK pada `.cargo/config.toml` telah mengarah ke jalur Android SDK/NDK di komputer Anda, lalu jalankan:
```powershell
cd eXambat\android
.\gradlew.bat assembleRelease
```

---

## Lisensi

Proyek ini dirilis di bawah lisensi **MIT**.
