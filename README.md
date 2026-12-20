# GraceBeam

GraceBeam adalah aplikasi gratis untuk menampilkan lirik lagu, ayat Alkitab, pengumuman, serta gambar dan video latar ke layar proyektor saat ibadah. Satu layar dipakai operator untuk menyiapkan dan mengatur, layar lain (proyektor atau TV) menampilkan hasilnya ke jemaat.

Aplikasinya dibuat dengan Rust dan Tauri 2, jadi ukurannya kecil (installer sekitar 2,5 MB) dan tidak perlu internet untuk dipakai. Semua teks di aplikasi memakai bahasa Indonesia.

![Layar operator GraceBeam saat ibadah berjalan](docs/01-utama.png)

![Tampilan di layar proyektor](docs/02-layar-proyektor.png)

## Daftar isi

1. [Fitur](#fitur)
2. [Sistem yang didukung](#sistem-yang-didukung)
3. [Cara memasang](#cara-memasang)
4. [Mengenal layar operator](#mengenal-layar-operator)
5. [Langkah saat ibadah](#langkah-saat-ibadah)
6. [Lagu](#lagu)
7. [Pindah dari EasyWorship](#pindah-dari-easyworship)
8. [Alkitab](#alkitab)
9. [Gambar dan video latar](#gambar-dan-video-latar)
10. [Mengatur tampilan](#mengatur-tampilan)
11. [Tombol keyboard dan remote presentasi](#tombol-keyboard-dan-remote-presentasi)
12. [Pertanyaan yang sering muncul](#pertanyaan-yang-sering-muncul)
13. [Untuk pengembang](#untuk-pengembang)
14. [Hak cipta dan lisensi](#hak-cipta-dan-lisensi)

## Fitur

- **Dua layar.** Layar operator untuk mengatur, layar proyektor untuk jemaat. Layar proyektor otomatis dibuka penuh di monitor kedua.
- **Persiapan dulu, baru tayang.** Slide dicek dulu di panel Persiapan. Yang tampil ke jemaat baru berubah saat tombol **Tayangkan ke layar** diklik.
- **Tombol darurat.** **Layar hitam**, **Sembunyikan teks**, dan **Logo** bisa diklik kapan saja. Klik sekali lagi untuk kembali.
- **Daftar lagu dengan pencarian cepat.** Cari dari judul, penulis, atau potongan lirik. Ribuan lagu tetap terasa instan karena memakai indeks pencarian SQLite FTS5.
- **Pencarian yang memaafkan salah ketik.** `amazng grce` tetap menemukan Amazing Grace, `Mazmr 23` tetap dibaca Mazmur 23. Lagu yang sering dipakai di jadwal muncul paling atas.
- **Impor dari EasyWorship 6 dan 7**, OpenLyrics, dan file teks biasa.
- **Alkitab.** Ketik ayat seperti `Yoh 3:16`, `Mzm 23`, atau `1 Kor 13:4-7`. Bisa memakai banyak versi sekaligus (format OSIS dan Zefania). Nama kitab di layar selalu dalam bahasa Indonesia.
- **Teks bebas** untuk pengumuman, liturgi, atau tata ibadah.
- **Gambar dan video latar** dari folder di komputer, termasuk folder media bawaan EasyWorship.
- **Jadwal ibadah** yang bisa disimpan dan dibuka lagi minggu depan. Kalau aplikasi tertutup sebelum disimpan, jadwalnya tetap ada saat dibuka kembali.
- **Tampilan bisa diatur**: jenis dan ukuran huruf, warna, bayangan, garis tepi, posisi teks, latar, logo, dan lama perpindahan slide. Teks yang panjang otomatis mengecil supaya muat.
- **Bisa dikendalikan dengan keyboard** dan remote presentasi (clicker).

## Sistem yang didukung

| Sistem | Versi | Installer |
|---|---|---|
| Windows | Windows 10 dan Windows 11, 64-bit (x64 dan ARM64) | `GraceBeam_x.y.z_x64-setup.exe`, `GraceBeam_x.y.z_arm64-setup.exe` |
| macOS | macOS 10.15 Catalina ke atas, Mac Intel dan Apple Silicon (M1 ke atas) | `GraceBeam_x.y.z_universal.dmg` |
| Linux | Ubuntu 22.04 ke atas, Debian 12 ke atas, Fedora 36 ke atas, dan distro lain yang punya WebKitGTK 4.1 (x64 dan ARM64) | `.deb`, `.rpm`, `.AppImage` (AppImage untuk x64) |

Yang **tidak** didukung:

- **Windows 7, 8, dan 8.1.** GraceBeam butuh Microsoft WebView2, dan WebView2 sudah tidak mendukung versi Windows itu.
- **Windows dan Linux 32-bit.**
- **macOS 10.14 ke bawah.**

Spesifikasi komputer: aplikasinya sendiri sekitar 5,5 MB. Di mesin uji (Linux tanpa kartu grafis), satu operator plus satu layar proyektor memakai sekitar 300 sampai 500 MB RAM, sebagian besar untuk komponen tampilan web bawaan sistem. Laptop dengan RAM 4 GB seharusnya cukup. RAM 2 GB belum pernah dicoba.

## Cara memasang

### Windows

1. Unduh file `GraceBeam_..._x64-setup.exe` dari halaman [Releases](https://github.com/delonvibecoding/GraceBeam/releases). Untuk laptop Windows ARM (misalnya Snapdragon), pilih yang `arm64`.
2. Klik dua kali file tersebut. Kalau muncul peringatan "Windows protected your PC", klik **More info** lalu **Run anyway**. Peringatan ini muncul karena installer belum ditandatangani sertifikat berbayar.
3. Ikuti langkah di installer. Tidak perlu hak administrator.
4. Kalau komputer belum punya WebView2 (jarang, karena Windows 10 dan 11 biasanya sudah punya), installer akan mengunduhnya. Langkah ini saja yang butuh internet.

### macOS

1. Unduh file `.dmg`, buka, lalu seret GraceBeam ke folder **Applications**.
2. Saat pertama dibuka, macOS mungkin bilang aplikasinya tidak bisa diverifikasi. Klik kanan ikon GraceBeam, pilih **Open**, lalu **Open** sekali lagi. Ini hanya perlu sekali.

### Linux

- Ubuntu atau Debian: `sudo apt install ./GraceBeam_..._amd64.deb`
- Fedora: `sudo dnf install ./GraceBeam-...x86_64.rpm`
- Distro lain: beri izin jalan lalu jalankan file AppImage: `chmod +x GraceBeam_*.AppImage && ./GraceBeam_*.AppImage`

Untuk memutar video latar di Linux, pasang juga plugin GStreamer: `sudo apt install gstreamer1.0-plugins-good gstreamer1.0-libav`.

## Mengenal layar operator

Layar operator terbagi jadi empat bagian:

| Bagian | Isinya |
|---|---|
| **Jadwal ibadah** (kiri atas) | Urutan acara ibadah: lagu, ayat, teks, gambar. Klik untuk menyiapkan, seret untuk mengubah urutan. |
| **Persiapan** (tengah atas) | Slide acara yang dipilih. Jemaat belum melihat apa pun dari sini. |
| **Sedang tayang** (kanan atas, berbingkai merah) | Persis yang sedang dilihat jemaat, plus tombol Sebelumnya, Berikutnya, dan tombol darurat. |
| **Cari dan tambah** (bawah) | Tab Lagu, Alkitab, Teks bebas, serta Gambar dan video. Dari sini acara ditambahkan ke jadwal. |

Di kanan atas ada tombol **Nyalakan proyektor**. Lampu hijau di sebelahnya berarti layar proyektor sedang menyala.

Saat **Layar hitam**, **Sembunyikan teks**, atau **Logo** aktif, panel Sedang tayang menampilkan tanda merah supaya operator tidak lupa.

![Layar hitam sedang aktif](docs/08-layar-hitam.png)

## Langkah saat ibadah

1. Colokkan proyektor atau TV ke laptop. Di Windows, tekan `Windows + P` dan pilih **Extend** (bukan Duplicate).
2. Buka GraceBeam, lalu klik **Nyalakan proyektor**. Kalau ada lebih dari satu monitor, pilih monitornya di kotak sebelah tombol.
3. Di bagian bawah, cari lagu atau ayat, lalu klik **Tambah ke jadwal**. Ulangi untuk semua acara.
4. Klik **Simpan** supaya jadwalnya bisa dibuka lagi nanti.
5. Saat ibadah mulai, klik acara pertama di **Jadwal ibadah**. Slide-nya muncul di **Persiapan**.
6. Klik slide pertama, lalu klik **Tayangkan ke layar** (atau tekan `Enter`).
7. Pindah slide dengan **Berikutnya** dan **Sebelumnya**, tombol panah, spasi, atau remote presentasi. Bisa juga klik langsung slide di panel Sedang tayang.
8. Untuk acara berikutnya, klik acara itu di jadwal, lalu **Tayangkan ke layar** lagi.
9. Kalau ada yang salah tampil, klik **Layar hitam** (atau tekan `B`). Klik lagi untuk kembali.

Panduan singkat ini juga muncul di aplikasi lewat tombol **Bantuan**.

![Panduan singkat di dalam aplikasi](docs/07-panduan.png)

## Lagu

### Mencari dan menambah lagu

Ketik judul, nama penulis, atau potongan lirik di kotak pencarian tab **Lagu**. Hasilnya langsung muncul. Klik lagu untuk melihat liriknya, lalu klik **Tambah ke jadwal**. Klik dua kali di daftar juga langsung menambah ke jadwal.

Beberapa hal yang membantu saat terburu-buru:

- **Salah ketik tetap ketemu.** Kalau pencarian biasa menemukan kurang dari 8 lagu, GraceBeam juga mencari lagu yang judul atau baris pertamanya mirip, misalnya `swet sond` untuk "Sweet the sound". Huruf beraksen juga disamakan, jadi `cafe` menemukan `café`.
- **Lagu yang sering dipakai di atas.** Saat kotak pencarian kosong, urutan lagu memakai riwayat jadwal yang pernah disimpan. Lagu yang sering dan baru-baru ini dinyanyikan naik ke atas. Lagu yang lama tidak dipakai pelan-pelan turun lagi.
- **Kecepatan.** Di mesin uji, mencari dengan salah ketik di antara 10.000 lagu butuh sekitar 70 milidetik.

Semua ini berjalan di komputer sendiri, tanpa internet dan tanpa layanan AI.

### Menulis atau mengubah lagu

Klik **Tulis lagu baru**, atau pilih lagu lalu klik **Ubah**.

![Editor lagu](docs/06-editor-lagu.png)

Cara menulis lirik:

```
[Bait 1]
Baris pertama bait satu
Baris kedua bait satu

[Reff]
Baris pertama reff
Baris kedua reff

[Bait 2]
Baris pertama bait dua

[Reff]
```

- Nama bagian ditulis di dalam kurung siku: `[Bait 1]`, `[Reff]`, `[Pra-reff]`, `[Bridge]`, `[Intro]`, `[Penutup]`, `[Tag]`. Nama Inggris seperti `[Verse 1]`, `[Chorus]`, dan `[Pre-Chorus]` juga dikenali.
- Kalau reff dinyanyikan lagi, cukup tulis `[Reff]` lagi tanpa isi. Urutan nyanyinya otomatis jadi Bait 1, Reff, Bait 2, Reff.
- Baris kosong di dalam satu bagian artinya pindah ke slide berikutnya.
- Kalau liriknya ditempel tanpa nama bagian, setiap bait yang dipisah baris kosong dianggap Bait 1, Bait 2, dan seterusnya.
- Bagian yang lebih panjang dari batas baris per slide (bawaan 4 baris) dipecah rata. Contohnya, bait 5 baris jadi 3 baris dan 2 baris.
- Urutan nyanyi juga bisa ditulis manual di kolom **Urutan nyanyi**, misalnya `v1 c v2 c b c`. Kodenya: `v1` Bait 1, `c` Reff, `p` Pra-reff, `b` Bridge, `i` Intro, `e` Penutup, `t` Tag.

### Impor dan simpan lagu ke file

Klik **Impor lagu** dan pilih satu atau banyak file sekaligus:

| Jenis file | Keterangan |
|---|---|
| `Songs.db` dari EasyWorship 6 atau 7 | Lihat [Pindah dari EasyWorship](#pindah-dari-easyworship). |
| `.xml` OpenLyrics | Format terbuka yang dipakai banyak aplikasi lain. |
| `.txt` | Lirik dengan format di atas. Baris paling atas boleh berisi `Judul:`, `Penulis:`, `Hak cipta:`, `CCLI:`, dan `Urutan:`. |

Ribuan lagu diimpor sekaligus dalam beberapa detik. Lagu yang judulnya sama dan liriknya sama (beda huruf besar kecil, tanda baca, atau spasi tidak dihitung) dengan lagu yang sudah ada akan dilewati, jadi impor ulang tidak membuat lagu dobel. Setelah impor, GraceBeam memberi tahu berapa lagu yang dilewati beserta satu contohnya.

**Simpan ke file** menyimpan lagu terpilih sebagai file OpenLyrics `.xml`, misalnya untuk dibagikan ke gereja lain.

## Pindah dari EasyWorship

GraceBeam bisa membaca daftar lagu EasyWorship 6 dan 7 secara langsung. File EasyWorship hanya dibaca, tidak diubah.

1. Cari folder database EasyWorship. Biasanya ada di dalam folder `Softouch\Easyworship\...\Databases\Data` di folder Documents (sering di `C:\Users\Public\Documents`). Kalau ragu, cari file bernama `Songs.db` dengan pencarian Windows.
2. Pastikan `Songs.db` dan `SongWords.db` ada di folder yang sama. Kalau mau memindahkan ke komputer lain, salin keduanya bersama-sama.
3. Di GraceBeam, buka tab **Lagu**, klik **Impor lagu**, lalu pilih `Songs.db`.

Judul, penulis, hak cipta, dan lirik ikut terbawa. Baris nama bagian seperti `Verse 1` atau `Chorus` di lirik EasyWorship diubah jadi bagian lagu di GraceBeam.

Catatan jujur tentang fitur ini:

- Pembaca database EasyWorship ini baru diuji dengan file uji yang dibuat sendiri mengikuti susunan database EasyWorship 6/7. **Belum diuji dengan database EasyWorship asli.** Kalau hasil impor ada yang aneh, kirim contoh `Songs.db` dan `SongWords.db` lewat Issues supaya bisa diperbaiki.
- EasyWorship 2009 dan versi sebelumnya memakai format database lain dan **belum bisa** diimpor.
- File Alkitab EasyWorship (`.ewb`) **belum bisa** dibaca. Formatnya tidak terbuka, jadi butuh contoh file asli untuk dipelajari dengan aman. Untuk sementara, pakai modul Alkitab format OSIS atau Zefania.
- Gambar dan video latar EasyWorship bisa langsung dipakai lewat tab **Gambar dan video**. Lihat bagian berikut.

## Alkitab

![Tab Alkitab](docs/03-alkitab.png)

1. Buka tab **Alkitab** dan pilih versi.
2. Ketik ayat di kotak **Ayat yang mau ditampilkan**. Ayatnya langsung muncul di kanan.
3. Klik **Tambah ke jadwal**. Setiap ayat jadi satu slide.

Cara menulis ayat yang dikenali:

| Ditulis | Artinya |
|---|---|
| `Yoh 3:16` | Satu ayat |
| `Yoh 3:16-18` | Ayat 16 sampai 18 |
| `Yoh 3:16-4:2` | Lintas pasal |
| `Mzm 23` | Satu pasal penuh |
| `Kej 1-2` | Pasal 1 sampai 2 |
| `1 Kor 13:4-7` atau `1Kor 13.4-7` | Spasi dan titik juga boleh |

Nama kitab boleh lengkap (`Yohanes`), singkatan LAI (`Yoh`, `Mzm`, `Kis`, `Why`), nama Inggris (`John`, `Psalm`), atau awal kata (`Kisah`, `Hakim`). Salah ketik satu atau dua huruf juga dikenali, misalnya `Mazmr`, `Yohanse`, `Yohnes`, atau `Kejadin`.

Kotak **Atau cari kata di dalam ayat** mencari ayat yang memuat kata tertentu.

### Menambah versi Alkitab

Klik **Tambah versi Alkitab** dan pilih file modul format **OSIS XML** atau **Zefania XML**. Ukurannya bebas. Satu Alkitab lengkap (sekitar 31.000 ayat) masuk dalam beberapa detik.

GraceBeam hanya membawa contoh beberapa pasal King James Version (domain publik). Terjemahan seperti TB dari Lembaga Alkitab Indonesia memiliki hak cipta, jadi **tidak** disertakan. Pakai modul yang izinnya kamu punya.

## Gambar dan video latar

![Tab Gambar dan video](docs/04-media.png)

1. Buka tab **Gambar dan video**, lalu klik **Tambah folder**. Folder media EasyWorship juga bisa dipilih.
2. Semua gambar dan video di folder itu (termasuk subfolder) muncul di kanan.
3. Klik **Ke jadwal** untuk menampilkannya sebagai slide, atau **Jadikan latar** untuk memakainya di belakang semua lirik dan ayat.

Format yang bisa dipakai:

- Gambar: JPG, PNG, WEBP, GIF, BMP, SVG, AVIF.
- Video: MP4, WEBM, MOV, M4V, MKV. Video latar diputar berulang tanpa suara.

Video WMV, AVI, dan MPG (sering dipakai di paket latar lama) **tidak bisa diputar** oleh komponen tampilan di Windows, macOS, maupun Linux. Ubah dulu ke MP4, misalnya dengan [HandBrake](https://handbrake.fr) yang gratis.

## Mengatur tampilan

Klik **Tampilan** di kanan atas. Semua perubahan langsung terlihat di contoh sebelah kanan, lalu klik **Simpan tampilan** supaya dipakai di layar proyektor.

![Pengaturan tampilan](docs/05-tampilan.png)

- **Huruf**: jenis, ukuran maksimal, ketebalan, jarak antarbaris, warna, huruf kapital, bayangan, dan garis tepi. Huruf bawaan Atkinson Hyperlegible Next sudah dibawa aplikasi, jadi tampilannya sama di semua komputer. Huruf ini dirancang supaya mudah dibaca dari jauh, misalnya huruf `I`, `l`, dan angka `1` bentuknya jelas berbeda.
- **Posisi teks**: rata kiri, tengah, atau kanan, letak atas, tengah, atau bawah, jarak dari tepi, jumlah baris lirik per slide, dan tulisan judul atau ayat di bagian bawah.
- **Latar dan logo**: warna latar, gambar atau video latar, tingkat gelap latar supaya teks tetap terbaca, logo untuk tombol Logo, dan lama perpindahan slide.

**Kembalikan ke bawaan** mengembalikan semua pengaturan huruf dan posisi ke awal, tanpa menghapus latar dan logo.

## Tombol keyboard dan remote presentasi

| Tombol | Fungsi |
|---|---|
| `Spasi`, `→`, `PgDn` | Slide berikutnya |
| `←`, `PgUp`, `Backspace` | Slide sebelumnya |
| `Enter` | Tayangkan slide dari Persiapan |
| `↑`, `↓` | Pindah acara di jadwal |
| `1` sampai `9` | Lompat ke slide nomor itu |
| `B` atau `.` | Layar hitam |
| `C` | Sembunyikan teks |
| `L` | Logo |
| `Esc` | Kembali normal |
| `Ctrl + F` | Cari lagu |
| `Ctrl + S` | Simpan jadwal |
| `F5` | Nyalakan layar proyektor |

Tombol-tombol ini tidak aktif saat sedang mengetik di kotak teks, jadi aman. Remote presentasi biasanya mengirim `PgUp` dan `PgDn`, jadi langsung bisa dipakai tanpa pengaturan.

## Pertanyaan yang sering muncul

**Layar proyektor muncul di laptop, bukan di proyektor.**
Pastikan mode tampilan Windows adalah **Extend** (`Windows + P`). Lalu pilih monitor proyektor di kotak sebelah tombol **Nyalakan proyektor**. Kalau proyektor baru dicolok setelah GraceBeam dibuka, klik **Matikan proyektor** lalu **Nyalakan proyektor** lagi.

**Teksnya kekecilan atau kebesaran.**
Atur **Ukuran maksimal** dan **Baris lirik per slide** di **Tampilan**. Teks yang terlalu panjang otomatis mengecil, jadi lebih baik kurangi jumlah baris per slide daripada mengecilkan huruf.

**Video latar tidak bergerak di layar operator.**
Itu disengaja supaya laptop tetap ringan. Video hanya diputar di layar proyektor. Kalau di layar proyektor juga tidak jalan, cek formatnya (lihat [Gambar dan video latar](#gambar-dan-video-latar)).

**Data lagu disimpan di mana? Bagaimana cara backup?**
Semua lagu, Alkitab, jadwal, dan pengaturan ada di satu file `gracebeam.db`:

- Windows: `%APPDATA%\io.github.delonvibecoding.gracebeam\`
- macOS: `~/Library/Application Support/io.github.delonvibecoding.gracebeam/`
- Linux: `~/.local/share/io.github.delonvibecoding.gracebeam/`

Untuk backup, tutup GraceBeam lalu salin file itu. Untuk memindahkan ke komputer lain, salin file itu ke folder yang sama di komputer baru.

**Apakah butuh internet?**
Tidak. Internet hanya dibutuhkan di Windows kalau WebView2 belum terpasang saat instalasi.

## Untuk pengembang

### Struktur proyek

```
crates/gracebeam-core/   Logika inti tanpa tampilan: database, pencarian, lagu, impor
                         (EasyWorship, OpenLyrics, OSIS, Zefania), referensi ayat,
                         jadwal, tema, dan status layar proyektor
src-tauri/               Aplikasi Tauri: perintah untuk tampilan, jendela proyektor,
                         daftar monitor, data contoh
ui/                      Tampilan HTML, CSS, dan JavaScript biasa tanpa framework
                         index.html (operator) dan live.html (layar proyektor)
samples/                 Lagu dan Alkitab contoh (domain publik)
tests/ui/                Tes modul JavaScript
docs/                    Gambar untuk README
```

### Build sendiri

Butuh [Rust](https://rustup.rs) versi stabil dan Tauri CLI:

```bash
cargo install tauri-cli --version "^2" --locked
```

Library sistem yang dibutuhkan:

- Windows: Visual Studio Build Tools dengan komponen "Desktop development with C++".
- macOS: Xcode Command Line Tools (`xcode-select --install`).
- Ubuntu atau Debian:

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
```

Lalu:

```bash
cd src-tauri
cargo tauri dev      # jalankan langsung
cargo tauri build    # buat installer di target/release/bundle/
```

### Tes

```bash
cargo test -p gracebeam-core                          # 46 tes logika inti
cargo clippy --workspace --all-targets -- -D warnings
npm test                                              # 12 tes JavaScript (cukup Node.js, tanpa npm install)
```

Yang dites antara lain: database dan migrasi, simpan dan cari lagu, impor ribuan lagu sekaligus, pembaca teks lagu, pembagian slide, urutan nyanyi, pembaca OpenLyrics, OSIS, Zefania, RTF, dan database EasyWorship, daftar 66 kitab, pembaca referensi ayat, jadwal, pengaman pengaturan tampilan, status layar proyektor, pemindai folder media, pencarian tahan salah ketik (termasuk kecepatan di 10.000 lagu), tombol keyboard, dan perhitungan ukuran huruf otomatis.

### Membuat installer lewat GitHub

Setiap push ke `main` menjalankan GitHub Actions (`.github/workflows/ci.yml`): tes, lalu membuat installer Windows x64 dan ARM64, macOS universal, serta Linux x64 dan ARM64. Hasilnya bisa diunduh di tab **Actions**. Push tag berawalan `v` (misalnya `v0.3.0`) juga menerbitkan rilis di halaman **Releases** berisi semua installer.

### Apa yang sudah dan belum diuji

Sudah:

- Semua tes otomatis di atas, dan clippy tanpa peringatan.
- Build di Linux, plus alur lengkap di dua monitor virtual: tambah lagu, ayat, teks, dan latar ke jadwal, tayangkan, pindah slide, layar hitam, tampilan, editor lagu, simpan dan buka jadwal, di ukuran layar 1366×768 dan 1600×900.
- Build installer Windows x64 dan ARM64, macOS universal, serta Linux x64 dan ARM64 di GitHub Actions berhasil.

Belum:

- Proyektor atau monitor fisik sungguhan.
- Menjalankan aplikasinya langsung di Windows dan macOS (baru build-nya).
- Impor dari database EasyWorship asli (baru dengan file uji).
- Pemutaran video latar sungguhan dan modul Alkitab lengkap yang besar.

### Prinsip clean-room

GraceBeam ditulis dari nol berdasarkan pengetahuan umum tentang fitur aplikasi presentasi ibadah. Tidak ada program komersial yang dibongkar atau didekompilasi, dan tidak ada kode, gambar, logo, nama, atau teks dari produk lain yang disalin. Impor database EasyWorship hanya membaca file SQLite milik pengguna sendiri untuk memindahkan data mereka. Detailnya ada di [SPEC.md](SPEC.md).

## Hak cipta dan lisensi

- Kode GraceBeam memakai lisensi MIT. Lihat [LICENSE](LICENSE).
- Huruf Atkinson Hyperlegible Next (The Atkinson Hyperlegible Next Project Authors) memakai SIL Open Font License. Lihat [ui/fonts/OFL.txt](ui/fonts/OFL.txt).
- Lagu contoh (Amazing Grace, Blessed Assurance, Holy, Holy, Holy) adalah domain publik.
- Alkitab contoh adalah cuplikan King James Version: domain publik di sebagian besar negara, tetapi di Inggris dilindungi Crown patent.
- Lirik lagu modern dan banyak terjemahan Alkitab memiliki hak cipta. Gereja biasanya butuh lisensi (misalnya CCLI) untuk menampilkannya.

Dikembangkan oleh Delong.
