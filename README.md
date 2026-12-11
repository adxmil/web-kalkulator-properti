# 🏢 Web Kalkulator Properti & M&E

Aplikasi berbasis web untuk analisis penilaian properti dan mesin berdasarkan Standar Penilaian Indonesia (SPI).

## Menjalankan secara lokal

```bash
cargo run --release
```

Buka `http://localhost:8080`.

Untuk deployment, gunakan `Dockerfile`. Server membaca environment variable `PORT` dan mendengarkan pada `0.0.0.0`, sehingga dapat dijalankan oleh layanan hosting web.
