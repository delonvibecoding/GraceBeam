//! Tests for the EasyWorship 6/7 importer.
//!
//! NOTE: the fixture below is built by hand from the publicly visible shape of an EasyWorship
//! library (two SQLite files, lyrics as RTF). It has NOT been checked against a real
//! EasyWorship export yet, so it proves the importer handles this layout, not that every real
//! library looks like this.

use std::path::PathBuf;

use gracebeam_core::easyworship::{ew_lyrics_to_editor_text, read_songs, rtf_to_text};
use gracebeam_core::Db;
use rusqlite::{params, Connection};

fn tmp_dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("gb-ew-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

const RTF_1: &str = r"{\rtf1\ansi\deff0{\fonttbl{\f0 Tahoma;}}{\colortbl;\red0\green0\blue0;}{\*\generator Test;}\pard\f0\fs60 Verse 1\par Amazing grace! How sweet the sound\par That saved a wretch like me\par\par Chorus\par My chains are gone\line I've been set free\par}";

#[test]
fn rtf_basics() {
    assert_eq!(rtf_to_text("plain\r\ntext"), "plain\ntext");
    assert_eq!(rtf_to_text(r"{\rtf1 a\par b}"), "a\nb");
    assert_eq!(rtf_to_text(r"{\rtf1 Caf\'e9 \'93ok\'94}"), "Café “ok”");
    assert_eq!(rtf_to_text(r"{\rtf1\uc1 Tuhan \u8211? Yesus}"), "Tuhan – Yesus");
    assert_eq!(rtf_to_text(r"{\rtf1 \{x\} \\ y}"), "{x} \\ y");
    assert_eq!(rtf_to_text(r"{\rtf1{\fonttbl{\f0 Arial;}}{\*\unknown junk}visible}"), "visible");
    assert_eq!(rtf_to_text(r"{\rtf1 a\par\par\par\par b\par\par}"), "a\n\nb");
    assert_eq!(rtf_to_text(r"{\rtf1 \u-3913?}"), "\u{f0b7}", "negative \\u values wrap to 16 bit");
}

#[test]
fn label_lines_become_headers() {
    let t = ew_lyrics_to_editor_text("Verse 1\nline\nChorus:\nAmazing chorus words\nReff\nPre-Chorus");
    assert_eq!(t, "[Verse 1]\nline\n[Chorus]\nAmazing chorus words\n[Reff]\n[Pre-Chorus]");
}

fn make_library(dir: &std::path::Path, words_file: &str) {
    let songs = Connection::open(dir.join("Songs.db")).unwrap();
    songs
        .execute_batch(
            "CREATE TABLE song (rowid INTEGER PRIMARY KEY, title TEXT, author TEXT, copyright TEXT, administrator TEXT);",
        )
        .unwrap();
    songs.execute("INSERT INTO song VALUES (1, 'Amazing Grace', 'John Newton', 'Public domain', '')", []).unwrap();
    songs.execute("INSERT INTO song VALUES (2, 'Kosong', '', '', '')", []).unwrap();
    songs.execute("INSERT INTO song VALUES (3, 'Tanpa Label', NULL, NULL, '')", []).unwrap();
    let words = Connection::open(dir.join(words_file)).unwrap();
    words.execute_batch("CREATE TABLE word (rowid INTEGER PRIMARY KEY, song_id INTEGER, words TEXT);").unwrap();
    words.execute("INSERT INTO word(song_id, words) VALUES (?1, ?2)", params![1, RTF_1]).unwrap();
    words.execute("INSERT INTO word(song_id, words) VALUES (?1, ?2)", params![3, r"{\rtf1 Baris satu\par Baris dua\par\par Bait berikut}"]).unwrap();
}

#[test]
fn reads_songs_and_songwords() {
    let dir = tmp_dir("lib");
    make_library(&dir, "SongWords.db");
    let r = read_songs(&dir.join("Songs.db")).unwrap();
    assert_eq!(r.songs.len(), 2);
    assert_eq!(r.skipped.len(), 1, "song without lyrics is reported, not imported");
    let ag = &r.songs[0];
    assert_eq!(ag.title, "Amazing Grace");
    assert_eq!(ag.author, "John Newton");
    assert_eq!(ag.copyright, "Public domain");
    assert_eq!(ag.sections.len(), 2);
    assert_eq!(ag.sections[0].label, "Bait 1");
    assert_eq!(ag.sections[1].label, "Reff");
    assert_eq!(ag.sections[1].text, "My chains are gone\nI've been set free");
    let plain = &r.songs[1];
    assert_eq!(plain.sections.len(), 2, "no labels: one verse per stanza");
    assert_eq!(plain.author, "");

    // Import twice: the second run skips duplicates.
    let db = Db::open_in_memory().unwrap();
    let (n, errs) = db.save_songs(&r.songs).unwrap();
    assert_eq!((n, errs.len()), (2, 0));
    let (n2, errs2) = db.save_songs(&r.songs).unwrap();
    assert_eq!(n2, 0);
    assert_eq!(errs2.len(), 2);
    assert!(errs2[0].contains("sudah ada"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn finds_songwords_case_insensitively_and_reports_missing() {
    let dir = tmp_dir("case");
    make_library(&dir, "songwords.DB");
    assert_eq!(read_songs(&dir.join("Songs.db")).unwrap().songs.len(), 2);
    std::fs::remove_file(dir.join("songwords.DB")).unwrap();
    let err = read_songs(&dir.join("Songs.db")).unwrap_err().to_string();
    assert!(err.contains("SongWords.db"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn rejects_non_song_database() {
    let dir = tmp_dir("other");
    let c = Connection::open(dir.join("x.db")).unwrap();
    c.execute_batch("CREATE TABLE foo(a);").unwrap();
    drop(c);
    assert!(read_songs(&dir.join("x.db")).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn bulk_import_is_fast() {
    use gracebeam_core::model::{Section, Song};
    let songs: Vec<Song> = (0..3000)
        .map(|i| Song {
            title: format!("Lagu {i}"),
            sections: vec![Section { name: "v1".into(), label: "Bait 1".into(), text: format!("baris {i}\nbaris kedua") }],
            ..Song::default()
        })
        .collect();
    let db = Db::open_in_memory().unwrap();
    let t = std::time::Instant::now();
    let (n, _) = db.save_songs(&songs).unwrap();
    assert_eq!(n, 3000);
    assert!(t.elapsed().as_secs() < 20, "3000 songs took {:?}", t.elapsed());
    assert_eq!(db.search_songs("baris 2999", 5).unwrap()[0].title, "Lagu 2999");
}
