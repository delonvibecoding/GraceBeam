use gracebeam_core::books;
use gracebeam_core::fuzzy::{dice, edit_distance, normalize, score};
use gracebeam_core::model::{Section, Song};
use gracebeam_core::reference::parse;
use gracebeam_core::schedule::{Schedule, ScheduleItem};
use gracebeam_core::Db;

fn song(title: &str, lyrics: &str) -> Song {
    Song { title: title.into(), sections: vec![Section { name: "v1".into(), label: "Bait 1".into(), text: lyrics.into() }], ..Song::default() }
}

#[test]
fn text_helpers() {
    assert_eq!(normalize("  Kasih  Setia-Mu, Tuhan! "), "kasih setia mu tuhan");
    assert_eq!(normalize("Crème Brûlée"), "creme brulee");
    assert_eq!(normalize("'Twas grace"), "twas grace");
    assert_eq!(dice("grace", "grace"), 1.0);
    assert!(dice("grace", "grce") > 0.4);
    assert!(dice("grace", "mercy") < 0.2);
    assert_eq!(edit_distance("mazmur", "mazmr"), 1);
    assert_eq!(edit_distance("yohanes", "yohanse"), 1, "adjacent swap counts once");
    assert_eq!(edit_distance("", "abc"), 3);
    assert!(score("amazng grce", "amazing grace") > 0.55);
    assert!(score("blessed", "holy holy holy") < 0.3);
}

#[test]
fn song_search_forgives_typos() {
    let db = Db::open_in_memory().unwrap();
    db.save_song(&song("Amazing Grace", "How sweet the sound")).unwrap();
    db.save_song(&song("Blessed Assurance", "Jesus is mine")).unwrap();
    db.save_song(&song("Holy, Holy, Holy", "Lord God Almighty")).unwrap();
    let top = |q: &str| db.search_songs(q, 10).unwrap().first().map(|s| s.title.clone());
    assert_eq!(top("amazng grce").as_deref(), Some("Amazing Grace"));
    assert_eq!(top("blesed asurance").as_deref(), Some("Blessed Assurance"));
    assert_eq!(top("holly holy").as_deref(), Some("Holy, Holy, Holy"));
    assert_eq!(top("swet sond").as_deref(), Some("Amazing Grace"), "first line counts too");
    assert!(db.search_songs("zzzzqqq", 10).unwrap().is_empty(), "nonsense finds nothing");
    db.save_song(&song("Café Rohani", "Pagi yang cerah")).unwrap();
    assert_eq!(top("cafe rohani").as_deref(), Some("Café Rohani"), "accents are folded");
    // Exact matches still come first and are not duplicated.
    let r = db.search_songs("grace", 10).unwrap();
    assert_eq!(r[0].title, "Amazing Grace");
    assert_eq!(r.iter().filter(|s| s.title == "Amazing Grace").count(), 1);
}

#[test]
fn book_names_forgive_typos() {
    let n = |s: &str| books::find(s).map(|b| b.number);
    assert_eq!(n("Mazmr"), Some(19));
    assert_eq!(n("Yohanse"), Some(43));
    assert_eq!(n("Kejadin"), Some(1));
    assert_eq!(n("Yohnes"), Some(43));
    assert_eq!(n("Matiu"), Some(40), "prefix still wins");
    assert_eq!(n("Qwerty"), None);
    assert_eq!(n("Yoh"), Some(43), "exact abbreviations unchanged");
    assert_eq!(parse("Mazmr 23:1").unwrap().book, 19);
}

#[test]
fn empty_search_puts_often_used_songs_first() {
    let db = Db::open_in_memory().unwrap();
    let a = db.save_song(&song("Anugerah", "a")).unwrap();
    let b = db.save_song(&song("Bersyukur", "b")).unwrap();
    let z = db.save_song(&song("Zakharia", "z")).unwrap();
    assert_eq!(db.search_songs("", 10).unwrap()[0].id, a, "alphabetical without history");
    for _ in 0..2 {
        db.save_schedule(&Schedule { id: None, name: "Minggu".into(), items: vec![ScheduleItem::Song { song_id: z, title: "Zakharia".into() }] }).unwrap();
    }
    db.save_schedule(&Schedule { id: None, name: "Rabu".into(), items: vec![ScheduleItem::Song { song_id: b, title: "Bersyukur".into() }] }).unwrap();
    let order: Vec<i64> = db.search_songs("", 10).unwrap().iter().map(|s| s.id).collect();
    assert_eq!(order, vec![z, b, a]);
    let usage = db.song_usage().unwrap();
    assert!((usage[&z] - 2.0).abs() < 0.01);
}

#[test]
fn near_identical_reimport_is_skipped() {
    let db = Db::open_in_memory().unwrap();
    db.save_songs(&[song("Kasih Setia", "Kasih setia-Mu, Tuhan")]).unwrap();
    let (n, errs) = db.save_songs(&[song("kasih setia", "kasih setia Mu  Tuhan")]).unwrap();
    assert_eq!(n, 0);
    assert!(errs[0].contains("sudah ada"));
    let (n, _) = db.save_songs(&[song("Kasih Setia", "lirik yang berbeda")]).unwrap();
    assert_eq!(n, 1, "same title with different lyrics is a different song");
}

#[test]
fn typo_search_stays_fast_on_a_big_library() {
    let words = ["kasih", "setia", "tuhan", "yesus", "anugerah", "mulia", "hati", "damai", "terang", "jiwa", "pujian", "sukacita"];
    let songs: Vec<Song> = (0..10_000)
        .map(|i| {
            let t = format!("{} {} {}", words[i % 12], words[(i / 12) % 12], i);
            song(&t, &format!("{} {} baris {i}", words[(i / 7) % 12], words[(i / 3) % 12]))
        })
        .collect();
    let db = Db::open_in_memory().unwrap();
    db.save_songs(&songs).unwrap();
    let t = std::time::Instant::now();
    let r = db.search_songs("anugrah mulya", 20).unwrap();
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    println!("typo search over 10000 songs: {ms:.1} ms");
    assert!(!r.is_empty());
    let top: Vec<_> = r.iter().take(5).map(|s| s.title.as_str()).collect();
    assert!(r[0].title.starts_with("anugerah mulia"), "{top:?}");
    assert!(ms < 3000.0, "took {ms} ms");
}
