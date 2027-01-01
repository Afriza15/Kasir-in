# Kasir in

Aplikasi kasir offline (Tauri 2 + Rust + SQLite + Svelte) untuk Android, Windows, dan Linux.

## Fitur
- Akun admin & penjual, password Argon2, akun tersimpan (token sesi; admin tetap pakai PIN, 5x salah akan dihapus).
- Kasir: scan barcode HID, cari, ketuk; keranjang; bayar Tunai / QRIS.
- **Histori Transaksi**: filter hari ini / 7 / 30 hari / semua / rentang tanggal, metode, cari nomor-barang-kasir, detail.
- **Bahasa Indonesia / Inggris**: di layar login, tombol ID/EN (PC), dan Pengaturan. Mata uang tetap Rupiah.
- Kelola barang (1–3 kategori), jenis barang, nama toko, gambar QRIS, akun penjual.
- Tema gelap/terang, backup terenkripsi `.kasirin`, tombol Back (Android) / Esc (PC).

