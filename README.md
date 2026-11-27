<p align="center">
  <img src="desktop/src-tauri/icons/icon.png" width="120" alt="eXambat Logo" />
</p>

<h1 align="center">eXambat</h1>

<hr />

<p align="center">
  <b>eXam Browser &amp; Assessment Tool — Monorepo (Windows Teacher Console + Android Locked Exam Browser)</b><br />
  Suite pengawasan ujian kelas berbasis jaringan lokal (LAN) yang menggabungkan konsol peramban guru native di Windows (Rust + Tauri v2) dan aplikasi peramban ujian terkunci di Android (Kotlin + Rust JNI).
</p>

<p align="center">
  <img src="https://img.shields.io/badge/ARCHITECTURE-MONOREPO-18181b?style=for-the-badge&labelColor=333333" alt="Monorepo" />
  <img src="https://img.shields.io/badge/DESKTOP-RUST%20%2B%20TAURI%20v2-18181b?style=for-the-badge&logo=tauri&logoColor=white&labelColor=333333" alt="Tauri v2" />
  <img src="https://img.shields.io/badge/MOBILE-ANDROID%20KOTLIN%20%2B%20JNI-18181b?style=for-the-badge&logo=android&logoColor=white&labelColor=333333" alt="Android Kotlin" />
  <img src="https://img.shields.io/badge/LICENSE-MIT-18181b?style=for-the-badge&labelColor=333333" alt="MIT License" />
</p>

<br />

---

## Ringkasan Proyek

**eXambat** dirancang sebagai utilitas operasional ruang kelas dua permukaan (*dual-surface classroom proctoring suite*) yang berjalan penuh di jaringan lokal sekolah tanpa ketergantungan server eksternal:

1. **Konsol Guru (Windows Desktop — `desktop/`):** Peramban native multi-tab untuk membuka Google Forms, Drive, Quizizz, atau portal ujian, menyiarkan QR sesi ujian lewat LAN, memantau daftar siswa (*live roster*), menerima alarm pelanggaran, serta menyetujui permintaan keluar siswa secara langsung.
2. **Peramban Ujian Siswa (Android — `android/`):** Aplikasi Android terkunci dengan pemindai QR CameraX, verifikasi identitas peserta, dan proteksi sesi ujian terintegrasi dengan engine inti Rust melalui JNI (`crates/cbt-android-jni`).

---

## Fitur Utama

- **Siaran Sesi QR Lokal (LAN):** Guru menampilkan kode QR dan PIN sesi di proyektor kelas; siswa memindai langsung untuk masuk ke tautan ujian aktif.
- **Pemantauan Real-Time & Deteksi Pelanggaran:** Daftar kehadiran siswa langsung (*live roster*), notifikasi indikasi keluar aplikasi atau pelanggaran, dan persetujuan selesai ujian satu klik.
- **Peramban Guru Multi-Tab Native:** Mendukung tab proporsional, *Bookmark Bar*, riwayat penelusuran internal (`cbt://history`), pengaturan internal (`cbt://settings`), serta pemulihan cache situs tanpa memutus sesi login Google.
- **Tema Terang & Gelap Terpadu:** Mode terang (*Warm Ivory*) yang optimal untuk proyektor ruang kelas dan mode gelap (*Obsidian Charcoal*) tersinkronisasi penuh dengan WebView2.
- **Arsitektur Inti Rust Bersama:** Logika protokol sesi dan komunikasi dibagi secara konsisten antara aplikasi desktop dan Android melalui workspace Cargo.

---

## Struktur Monorepo

```text
eXambat/
├── Cargo.toml                 # Workspace Rust (cbt-core, cbt-android-jni, desktop)
├── crates/
│   ├── cbt-core/              # Protokol inti, sesi LAN, dan logika proctoring
│   └── cbt-android-jni/       # Bridge JNI Rust untuk klien Android
├── desktop/                   # Konsol Guru Windows (Vite + TypeScript + Tauri v2)
│   ├── src/
│   └── src-tauri/
├── android/                   # Aplikasi Peramban Ujian Siswa (Kotlin + Gradle)
└── DESIGN.md                  # Spesifikasi sistem desain Charcoal-Terracotta
```

---

## Cara Menjalankan & Build

### 1. Konsol Guru (Windows Desktop)
```powershell
cd desktop
npm.cmd install
npm.cmd run tauri dev      # Mode pengembangan
npm.cmd run tauri build    # Kompilasi binary rilis Windows (.exe)
```

### 2. Aplikasi Siswa (Android)
Pastikan Android SDK, Android NDK, dan target Rust Android telah terpasang, lalu kompilasi APK melalui Gradle:
```powershell
cd android
.\gradlew.bat assembleRelease
```

---

## Lisensi

Proyek ini dirilis di bawah lisensi **MIT**.
