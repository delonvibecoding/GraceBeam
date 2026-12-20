# Mimbar — Spesifikasi Fitur v1

Mimbar adalah aplikasi presentasi ibadah (lirik lagu, ayat Alkitab, teks, gambar/video latar) untuk dua layar: layar operator dan layar proyektor.

## Prinsip clean-room

- Spesifikasi ini ditulis dari **pengetahuan umum tentang kategori software presentasi ibadah** (fitur yang dijelaskan publik di halaman marketing dan manual berbagai produk sejenis), bukan dari membongkar program apa pun.
- Tidak ada binary, file data, format file berpemilik, aset gambar, logo, nama, atau teks UI dari produk komersial mana pun yang dibuka, didekompilasi, atau disalin.
- Format impor yang didukung hanya format **terbuka**: OpenLyrics (XML), teks polos, OSIS XML, Zefania XML.
- Data contoh yang dibundel hanya konten **domain publik** (himne abad 18–19 dan beberapa pasal KJV).

## Fitur inti (v1)

| Area | Perilaku |
|---|---|
| Dua jendela | Jendela **Operator** + jendela **Live** tanpa bingkai. Live bisa ditaruh full-screen di monitor yang dipilih. Kalau cuma ada satu monitor, Live dibuka sebagai jendela biasa supaya layar operator nggak ketutup. |
| Sinkronisasi state | State live (item aktif, slide aktif, mode tampilan, tema) dipegang backend Rust. Setiap perubahan dikirim ke semua jendela lewat event Tauri. Jendela Live yang baru dibuka mengambil state terakhir lewat command. |
| Database lagu | SQLite. Lagu punya judul, penulis, hak cipta, nomor CCLI, urutan bait, dan daftar bagian (Verse, Chorus, Pre-Chorus, Bridge, Intro, Ending, Tag, Other). |
| Pencarian lagu | SQLite FTS5 atas judul, penulis, dan lirik. Prefix match per kata ("kasi set" ketemu "Kasih Setia"), diakritik diabaikan, judul diberi bobot lebih. |
| Editor lagu | Format teks dengan header `[Verse 1]`, `[Chorus]`, `[Reff]`, dst. Header yang diulang dengan teks sama dianggap pengulangan dan masuk ke urutan bait. Lirik tanpa header dipecah per bait otomatis. |
| Pembagian slide | Tiap bagian lagu jadi slide; baris kosong di dalam bagian memaksa slide baru; bagian yang lebih panjang dari batas baris dipecah seimbang (5 baris, batas 4 → 3 + 2). |
| Impor lagu | OpenLyrics `.xml` (judul, penulis, hak cipta, CCLI, verseOrder, bait, `<br/>`, chord/komentar dibuang) dan `.txt` format editor. |
| Alkitab | Impor modul OSIS XML (bentuk container dan milestone `sID`/`eID`, catatan kaki dan judul perikop dibuang) dan Zefania XML. Banyak versi bisa disimpan. |
| Referensi ayat | Nama kitab Indonesia (LAI) dan Inggris, singkatan, dan prefix: `Yoh 3:16`, `Yoh 3:16-18`, `Yoh 3:16-4:2`, `Mzm 23`, `1 Kor 13:4-7`, `Kej 1-2`, `John 3.16`. |
| Cari ayat | FTS5 atas teks ayat per versi. |
| Jadwal ibadah | Antrian item (lagu, ayat, teks bebas, media). Urutan bisa digeser, item bisa dihapus, jadwal bisa disimpan dan dibuka lagi. |
| Preview & Live | Item yang dipilih tampil di panel Preview (grid slide + monitor kecil). **Go Live** mengirim item ke Live di slide yang dipilih. Panel Live menampilkan slide aktif dan bisa diklik untuk pindah. |
| Mode tampilan | **Black** (layar hitam), **Clear** (teks hilang, latar tetap), **Logo** (gambar logo). Toggle; tombol yang sama mematikan mode. |
| Tema | Font, ukuran, tebal, warna, bayangan, outline, huruf kapital, rata kiri/tengah/kanan, posisi atas/tengah/bawah, padding, footer, warna latar, gambar latar, video latar (loop, tanpa suara), peredup latar, durasi fade. Teks otomatis mengecil supaya muat. |
| Transisi | Crossfade teks dan latar, durasi dari tema (0 = langsung). |
| Shortcut | `Space`/`→`/`PageDown` next, `←`/`PageUp`/`Backspace` prev, `Enter` go live, `B` black, `C` clear, `L` logo, `Esc` normal, `Ctrl+F` cari, `Ctrl+S` simpan jadwal, `F5` buka Live, `1`–`9` lompat slide. Nggak aktif saat mengetik di input. |

## Di luar cakupan v1 (jujur)

- Impor PowerPoint/PDF, NDI/streaming output, stage display terpisah, remote kontrol dari HP, chord di layar, scripture multi-versi berdampingan, sinkronisasi cloud.
- Modul Alkitab berhak cipta (misalnya TB LAI) **tidak** dibundel. Pengguna mengimpor modul yang mereka punya izinnya.

## Kualitas

- Logika inti (database, pencarian, parser, importer, pembagian slide, state live, tema) ada di crate `mimbar-core` yang bisa dites tanpa GUI: `cargo test -p mimbar-core`.
- Modul frontend yang murni (shortcut, auto-fit teks, format) dites dengan `node --test`.
- `cargo clippy -- -D warnings` harus bersih.
