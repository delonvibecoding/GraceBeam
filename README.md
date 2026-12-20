# Mimbar

Aplikasi presentasi ibadah dua layar yang ringan dan gratis: lirik lagu, ayat Alkitab, teks pengumuman, dan gambar/video latar ke proyektor, dengan panel operator terpisah. Dibangun dengan **Rust + Tauri v2**, UI tanpa framework dan tanpa dependensi npm.

![Layar operator](docs/operator.png)

![Layar output](docs/output.png)

## Fitur

- **Dua jendela**: Operator dan Live. Live dibuka full-screen di monitor yang dipilih (atau otomatis di monitor yang bukan monitor operator). Kalau cuma satu monitor, Live dibuka sebagai jendela biasa.
- **State live dipegang backend Rust** dan disiarkan ke semua jendela lewat event Tauri, jadi operator dan proyektor selalu sinkron.
- **Database lagu SQLite + FTS5**: cari judul, penulis, atau lirik per prefix kata, diakritik diabaikan.
- **Editor lagu** dengan header `[Verse 1]`, `[Chorus]`/`[Reff]`, `[Pre-Chorus]`, `[Bridge]`, `[Intro]`, `[Ending]`, `[Tag]`. Header yang diulang otomatis jadi urutan (v1 c v2 c). Urutan juga bisa diisi manual.
- **Pembagian slide otomatis**: baris kosong = slide baru, bait panjang dipecah seimbang sesuai batas baris di tema.
- **Alkitab**: impor modul **OSIS XML** dan **Zefania XML**, lebih dari satu versi. Referensi pakai nama/singkatan Indonesia atau Inggris: `Yoh 3:16`, `Mzm 23`, `1 Kor 13:4-7`, `Yoh 3:16-4:2`, `Kej 1-2`, `John 3.16`. Cari kata di ayat juga pakai FTS5.
- **Jadwal ibadah**: lagu, ayat, teks bebas, gambar/video. Geser urutan (drag atau tombol), simpan, buka lagi. Draft jadwal otomatis tersimpan di jendela kalau aplikasi tertutup sebelum disimpan.
- **Preview → Go Live**, klik slide di panel Live untuk pindah.
- **Black / Clear / Logo** (toggle).
- **Tema**: font, ukuran, tebal, spasi baris, warna, bayangan, outline, kapital, rata, posisi vertikal, padding, footer, warna/gambar/video latar, peredup, logo, durasi fade. Teks otomatis mengecil kalau tidak muat.
- **Transisi crossfade** teks dan latar.
- **Impor/ekspor OpenLyrics** (`.xml`) dan impor teks polos (`.txt`).
- **Shortcut keyboard** (juga cocok untuk clicker presentasi yang mengirim PageUp/PageDown):

| Tombol | Aksi |
|---|---|
| `Space` `→` `PageDown` | Slide berikutnya |
| `←` `PageUp` `Backspace` | Slide sebelumnya |
| `Enter` | Go live dari preview |
| `↑` `↓` | Pindah item jadwal |
| `1`–`9` | Lompat ke slide live |
| `B` atau `.` | Black |
| `C` | Clear |
| `L` | Logo |
| `Esc` | Kembali normal |
| `Ctrl+F` | Cari lagu |
| `Ctrl+S` | Simpan jadwal |
| `F5` | Buka layar Live |

## Clean-room

Mimbar ditulis dari nol berdasarkan pengetahuan umum tentang fitur software presentasi ibadah yang dijelaskan secara publik. Tidak ada program komersial yang dibongkar, didekompilasi, atau dianalisis, dan tidak ada kode, aset, logo, nama, teks UI, atau format file berpemilik yang disalin. Format yang didukung hanya format terbuka (OpenLyrics, OSIS, Zefania, teks polos). Detail spesifikasi ada di [SPEC.md](SPEC.md).

## Data contoh dan hak cipta

- Lagu contoh: *Amazing Grace* (John Newton, 1779), *Blessed Assurance* (Fanny Crosby, 1873), *Holy, Holy, Holy* (Reginald Heber, 1826). Semuanya domain publik.
- Alkitab contoh: beberapa pasal **King James Version** (Kej 1:1-5, Mzm 23, Yoh 3:16-17, 1 Kor 13:4-7). KJV domain publik di kebanyakan negara, tapi di Inggris di bawah Crown patent.
- Terjemahan seperti **TB (LAI)** berhak cipta dan **tidak** dibundel. Impor modul yang lu punya izinnya lewat tab Alkitab → *Impor modul…*.
- Lirik lagu modern juga umumnya berhak cipta. Gereja biasanya butuh lisensi (misalnya CCLI) untuk menampilkannya.

## Build

Butuh Rust stable (diuji dengan 1.97) dan tauri-cli v2:

```bash
cargo install tauri-cli --version "^2" --locked
```

**Linux** (Debian/Ubuntu):

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
# untuk video latar:
sudo apt install gstreamer1.0-plugins-good gstreamer1.0-libav
```

**Windows**: butuh WebView2 (sudah ada di Windows 10/11) dan Visual Studio Build Tools (C++).

**macOS**: butuh Xcode Command Line Tools.

Jalankan mode dev atau build installer:

```bash
cd src-tauri
cargo tauri dev          # jalan langsung
cargo tauri build        # installer di target/release/bundle/
```

GitHub Actions (`.github/workflows/ci.yml`) menjalankan tes lalu membuat installer Linux (`.deb`, `.AppImage`), Windows (`.exe` NSIS, `.msi`), dan macOS (`.dmg`).

## Tes

```bash
cargo test -p mimbar-core                          # 33 tes logika inti
cargo clippy --workspace --all-targets -- -D warnings
npm test                                           # 12 tes modul UI (node --test, tanpa install)
```

Yang dites: skema dan migrasi database, CRUD dan pencarian lagu, sanitasi query FTS, parser teks lagu, pembagian slide, urutan bait, importer OpenLyrics/teks/OSIS/Zefania, tabel 66 kitab, parser referensi, lookup dan pencarian ayat, jadwal, sanitasi tema, state live (navigasi, mode, batas indeks), shortcut keyboard, algoritma auto-fit, dan helper UI.

## Struktur

```
crates/mimbar-core/   Logika inti tanpa GUI: db, songs, openlyrics, bible, osis, zefania,
                      books, reference, schedule, theme, live
src-tauri/            Shell Tauri: command IPC, monitor & jendela live, data contoh
ui/                   HTML/CSS/JS polos: operator (index.html) dan output (live.html)
samples/              Lagu dan Alkitab contoh (domain publik)
tests/ui/             Tes modul UI
```

Data disimpan di folder data aplikasi (`mimbar.db`):
Linux `~/.local/share/app.mimbar.worship/`, Windows `%APPDATA%\app.mimbar.worship\`, macOS `~/Library/Application Support/app.mimbar.worship/`.

## Status dan keterbatasan

Versi 0.1.0. Yang sudah dicek: build debug dan release di Linux, installer `.deb` 2,4 MB (binary 5,4 MB), dan alur utama di dua monitor virtual (Xvfb): tambah lagu dan ayat ke jadwal, go live, next/prev, black, tema, editor lagu, simpan dan buka jadwal.

Yang **belum** dites:

- Proyektor atau monitor fisik kedua (full-screen di sini dites tanpa window manager).
- Build dan jalan di Windows dan macOS (workflow CI sudah disiapkan tapi belum pernah jalan).
- Video latar sungguhan (di Linux tergantung plugin GStreamer).
- Modul Alkitab lengkap yang besar.

Belum ada: impor PowerPoint/PDF, stage display, remote dari HP, output NDI/streaming, chord di layar.

## Lisensi

MIT. Lihat [LICENSE](LICENSE).

Dikembangkan oleh Delong.
