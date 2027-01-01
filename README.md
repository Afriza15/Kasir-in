# Kasir in

Aplikasi kasir offline (Tauri 2 + Rust + SQLite + Svelte) untuk Android, Windows, dan Linux.

## Fitur
- Akun admin & penjual, password Argon2, akun tersimpan (token sesi; admin tetap pakai PIN, 5x salah akan dihapus).
- Kasir: scan barcode HID, cari, ketuk; keranjang; bayar Tunai / QRIS.
- **Histori Transaksi**: filter hari ini / 7 / 30 hari / semua / rentang tanggal, metode, cari nomor-barang-kasir, detail.
- **Bahasa Indonesia / Inggris**: di layar login, tombol ID/EN (PC), dan Pengaturan. Mata uang tetap Rupiah.
- Kelola barang (1–3 kategori), jenis barang, nama toko, gambar QRIS, akun penjual.
- Tema gelap/terang, backup terenkripsi `.kasirin`, tombol Back (Android) / Esc (PC).

## Struktur folder
```
src/                    Frontend Svelte + TypeScript
  App.svelte            Navigasi, scanner, Back/Esc
  pages/                Auth, Cashier, History, Products, Settings
  lib/                  api, i18n (ID/EN), state, scanner, nav, komponen
src-tauri/src/          Backend Rust
  lib.rs                Perintah Tauri + pemeriksaan hak akses
  auth.rs db.rs catalog.rs sales.rs backup.rs error.rs tests.rs
.github/workflows/      Build otomatis APK, Windows, Linux
```

## Build
Butuh Node 22+, Rust stabil, dan prasyarat Tauri: https://v2.tauri.app/start/prerequisites

```bash
npm ci
npm run tauri dev                 # menjalankan saat pengembangan
npm run check                     # cek tipe
cd src-tauri && cargo test        # tes backend
```

### PC
```bash
npm run tauri build -- --bundles nsis            # Windows (jalankan di Windows)
npm run tauri build -- --bundles deb,appimage    # Linux
```
Hasil ada di `src-tauri/target/release/bundle/`.

### Android
Pasang Android Studio (SDK, Platform-Tools, Build-Tools, Command-line Tools, NDK),
setel `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`, lalu:
```bash
rustup target add aarch64-linux-android armv7-linux-androideabi
npm run tauri android init
npm run tauri icon src-tauri/icons/icon.svg
npm run tauri android build -- --apk --debug --target aarch64 armv7
```

**APK rilis (dipakai di toko).** Buat kunci sekali saja dan simpan baik-baik:
```bash
keytool -genkey -v -keystore kasirin.jks -keyalg RSA -keysize 2048 -validity 10000 -alias kasirin
npm run tauri android build -- --apk --target aarch64 armv7
$ANDROID_HOME/build-tools/<versi>/apksigner sign --ks kasirin.jks --out kasirin.apk \
  src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release-unsigned.apk
```
Cara lain lewat Gradle: https://v2.tauri.app/distribute/sign/android/

### Tanpa memasang apa pun: GitHub Actions
Unggah folder ini ke repositori GitHub, buka **Actions → Build Kasir in → Run workflow**,
lalu unduh hasilnya (APK debug, installer Windows, paket Linux).
APK debug dari Actions bisa berganti kunci tiap build: pembaruan mengharuskan uninstall
(data hilang), jadi **buat backup dulu** atau pakai APK rilis.

## Checklist uji di perangkat
- [ ] Android: tombol Back (dialog → halaman sebelumnya → tekan dua kali keluar).
- [ ] Android: scanner USB OTG dan Bluetooth, termasuk saat kursor di kolom pencarian.
- [ ] Android: unggah gambar QRIS, simpan dan pilih berkas backup.
- [ ] Pindahkan backup Android → PC dan sebaliknya.
- [ ] Semua fitur dalam mode pesawat.

## Catatan
- Gambar referensi berisi banner promo, pajak platform, dan foto barang. PRD tidak memintanya,
  jadi tidak dibuat; kartu barang memakai inisial berwarna.
- Nama kategori/jenis adalah data milik toko, jadi tidak ikut diterjemahkan.
- Pilihan bahasa dan tema disimpan per perangkat.
- Data sebelum pemulihan disalin ke folder data aplikasi (`sebelum-pulihkan-*.db`, tidak terenkripsi).
- Font Poppins (lisensi OFL) dibundel di dalam aplikasi; tidak ada aset dari internet.
