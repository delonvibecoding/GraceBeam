# GraceBeam: spesifikasi fitur

GraceBeam adalah aplikasi presentasi ibadah (lirik lagu, ayat Alkitab, teks, gambar/video latar) untuk dua layar: layar operator dan layar proyektor.

## Prinsip clean-room

- Spesifikasi ini ditulis dari **pengetahuan umum tentang kategori software presentasi ibadah** (fitur yang dijelaskan publik di halaman marketing dan manual berbagai produk sejenis), bukan dari membongkar program apa pun.
- Tidak ada program, aset gambar, logo, nama, atau teks UI dari produk komersial mana pun yang dibongkar, didekompilasi, atau disalin.
- Format impor: OpenLyrics (XML), teks polos, OSIS XML, Zefania XML, dan **database lagu EasyWorship 6/7** (`Songs.db` + `SongWords.db`). Database EasyWorship hanya dibaca (mode read-only) supaya pengguna bisa memindahkan data lagu miliknya sendiri. Formatnya SQLite biasa; nama tabel dan kolom dicari saat program berjalan, tidak ada kode EasyWorship yang dibongkar.
- Data contoh yang dibundel hanya konten **domain publik** (himne abad 18–19 dan beberapa pasal KJV).

## Fitur inti

| Area | Perilaku |
|---|---|
| Dua jendela | Jendela **operator** dan **layar proyektor** tanpa bingkai. Layar proyektor dibuka penuh di monitor yang dipilih. Kalau cuma ada satu monitor, dibuka sebagai jendela biasa supaya layar operator tidak tertutup. |
| Sinkronisasi state | State live (item aktif, slide aktif, mode tampilan, tema) dipegang backend Rust. Setiap perubahan dikirim ke semua jendela lewat event Tauri. Jendela Live yang baru dibuka mengambil state terakhir lewat command. |
| Database lagu | SQLite. Lagu punya judul, penulis, hak cipta, nomor CCLI, urutan nyanyi, dan daftar bagian (Bait, Reff, Pra-reff, Bridge, Intro, Penutup, Tag, Lainnya). |
| Pencarian lagu | SQLite FTS5 atas judul, penulis, dan lirik. Prefix match per kata ("kasi set" ketemu "Kasih Setia"), diakritik diabaikan, judul diberi bobot lebih (bm25 10/3/1). Kalau hasil FTS kurang dari 8, ditambah pencocokan fuzzy atas judul dan baris pertama: trigram Dice per kata plus jarak edit Damerau (OSA), ambang skor 0,5. Saat kotak kosong, lagu diurutkan menurut frecency dari jadwal tersimpan (bobot meluruh dengan waktu paruh 45 hari). |
| Editor lagu | Format teks dengan header `[Bait 1]`, `[Reff]`, `[Pra-reff]`, dst. (nama Inggris seperti `[Verse 1]` dan `[Chorus]` juga dikenali). Header yang diulang dianggap pengulangan dan masuk ke urutan nyanyi. Lirik tanpa header dipecah per bait otomatis. |
| Pembagian slide | Tiap bagian lagu jadi slide; baris kosong di dalam bagian memaksa slide baru; bagian yang lebih panjang dari batas baris dipecah seimbang (5 baris, batas 4 → 3 + 2). |
| Impor lagu | EasyWorship 6/7 (`Songs.db` + `SongWords.db`, lirik RTF diubah ke teks), OpenLyrics `.xml`, dan `.txt`. Ribuan lagu disimpan dalam satu transaksi (savepoint per lagu). Lagu dengan judul sama (huruf besar kecil diabaikan) dan lirik sama setelah dinormalisasi (huruf kecil, aksen, tanda baca, dan spasi diabaikan) dilewati. |
| Alkitab | Impor modul OSIS XML (bentuk container dan milestone `sID`/`eID`, catatan kaki dan judul perikop dibuang) dan Zefania XML. Banyak versi bisa disimpan. |
| Referensi ayat | Nama kitab Indonesia (LAI) dan Inggris, singkatan, prefix, dan salah ketik (jarak edit maksimal 1 untuk nama sampai 6 huruf, 2 untuk yang lebih panjang; minimal 4 huruf diketik): `Yoh 3:16`, `Yoh 3:16-18`, `Yoh 3:16-4:2`, `Mzm 23`, `1 Kor 13:4-7`, `Kej 1-2`, `John 3.16`. |
| Cari ayat | FTS5 atas teks ayat per versi. |
| Jadwal ibadah | Antrian item (lagu, ayat, teks bebas, media). Urutan bisa digeser, item bisa dihapus, jadwal bisa disimpan dan dibuka lagi. |
| Persiapan dan Sedang tayang | Acara yang dipilih tampil di panel Persiapan. **Tayangkan ke layar** mengirimnya ke layar proyektor di slide yang dipilih. Panel Sedang tayang menampilkan slide aktif dan bisa diklik untuk pindah. |
| Mode tampilan | **Layar hitam**, **Sembunyikan teks** (latar tetap), **Logo**. Tombol yang sama mematikan mode. |
| Tema | Font, ukuran, tebal, warna, bayangan, outline, huruf kapital, rata kiri/tengah/kanan, posisi atas/tengah/bawah, padding, footer, warna latar, gambar latar, video latar (loop, tanpa suara), peredup latar, durasi fade. Teks otomatis mengecil supaya muat. |
| Transisi | Crossfade teks dan latar, durasi dari tema (0 = langsung). |
| Gambar dan video | Folder media (termasuk folder media EasyWorship) dipindai sampai 4 tingkat subfolder, maksimal 3.000 file. Bisa dijadikan slide atau latar. |
| Shortcut | `Space`/`→`/`PageDown` next, `←`/`PageUp`/`Backspace` prev, `Enter` go live, `B` black, `C` clear, `L` logo, `Esc` normal, `Ctrl+F` cari, `Ctrl+S` simpan jadwal, `F5` buka Live, `1`–`9` lompat slide. Nggak aktif saat mengetik di input. |

## Di luar cakupan v1 (jujur)

- Impor PowerPoint/PDF, NDI/streaming output, stage display terpisah, remote kontrol dari HP, chord di layar, scripture multi-versi berdampingan, sinkronisasi cloud.
- Modul Alkitab berhak cipta (misalnya TB LAI) **tidak** dibundel. Pengguna mengimpor modul yang mereka punya izinnya.

## Kualitas

- Logika inti (database, pencarian, parser, importer, pembagian slide, state live, tema) ada di crate `gracebeam-core` yang bisa dites tanpa GUI: `cargo test -p gracebeam-core`.
- Modul frontend yang murni (shortcut, auto-fit teks, format) dites dengan `node --test`.
- `cargo clippy -- -D warnings` harus bersih.
