use gracebeam_core::db::fts_query;
use gracebeam_core::model::{Section, Song};
use gracebeam_core::schedule::{Schedule, ScheduleItem};
use gracebeam_core::theme::{HAlign, Theme};
use gracebeam_core::{Db, Error};

fn song(title: &str, author: &str, lyrics: &str) -> Song {
    Song {
        title: title.into(),
        author: author.into(),
        sections: vec![Section { name: "v1".into(), label: "Verse 1".into(), text: lyrics.into() }],
        ..Song::default()
    }
}

#[test]
fn migrations_are_idempotent() {
    let dir = std::env::temp_dir().join(format!("gracebeam-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("m.db");
    let _ = std::fs::remove_file(&path);
    {
        let db = Db::open(&path).unwrap();
        db.save_song(&song("Persist", "", "x")).unwrap();
        assert_eq!(db.schema_version().unwrap(), 1);
    }
    let db = Db::open(&path).unwrap();
    assert_eq!(db.song_count().unwrap(), 1);
    assert_eq!(db.schema_version().unwrap(), 1);
    drop(db);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn fts_query_is_sanitized() {
    assert_eq!(fts_query("  "), None);
    assert_eq!(fts_query("kasih \"setia\" OR*"), Some("\"kasih\"* \"setia\"* \"OR\"*".into()));
    assert_eq!(fts_query("a-b"), Some("\"a\"* \"b\"*".into()));
}

#[test]
fn song_crud_and_search() {
    let db = Db::open_in_memory().unwrap();
    let a = db.save_song(&song("Kasih Setia-Mu", "Anonim", "Besar setia-Mu ya Tuhan")).unwrap();
    let b = db.save_song(&song("Amazing Grace", "John Newton", "How sweet the sound")).unwrap();
    db.save_song(&song("Café Song", "", "Crème brûlée")).unwrap();

    // Prefix + multi-word
    let r = db.search_songs("kasi set", 10).unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].id, a);
    // Lyrics + author
    assert_eq!(db.search_songs("sweet", 10).unwrap()[0].id, b);
    assert_eq!(db.search_songs("newton", 10).unwrap()[0].id, b);
    // Diacritics ignored both ways
    assert_eq!(db.search_songs("cafe", 10).unwrap().len(), 1);
    assert_eq!(db.search_songs("brulee", 10).unwrap().len(), 1);
    // Garbage FTS syntax must not error
    assert!(db.search_songs("\"(*)) AND NEAR", 10).is_ok());
    // Empty query lists alphabetically
    let all = db.search_songs("", 10).unwrap();
    assert_eq!(all.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), ["Amazing Grace", "Café Song", "Kasih Setia-Mu"]);
    assert_eq!(all[0].first_line, "How sweet the sound");

    // Update replaces sections and search index
    let mut s = db.get_song(b).unwrap();
    s.title = "Grace Amazing".into();
    s.sections[0].text = "brand new words".into();
    db.save_song(&s).unwrap();
    assert!(db.search_songs("sweet", 10).unwrap().is_empty());
    assert_eq!(db.search_songs("brand", 10).unwrap()[0].title, "Grace Amazing");
    assert_eq!(db.get_song(b).unwrap().sections.len(), 1);

    db.delete_song(a).unwrap();
    assert!(db.search_songs("kasih", 10).unwrap().is_empty());
    assert!(matches!(db.get_song(a), Err(Error::NotFound(_))));
    assert!(matches!(db.delete_song(a), Err(Error::NotFound(_))));
}

#[test]
fn song_validation() {
    let db = Db::open_in_memory().unwrap();
    assert!(matches!(db.save_song(&song("  ", "", "x")), Err(Error::Invalid(_))));
    assert!(matches!(db.save_song(&song("T", "", "  ")), Err(Error::Invalid(_))));
    let mut s = song("T", "", "x");
    s.id = Some(999);
    assert!(matches!(db.save_song(&s), Err(Error::NotFound(_))));
}

#[test]
fn theme_roundtrip_and_sanitize() {
    let db = Db::open_in_memory().unwrap();
    assert_eq!(db.load_theme().unwrap(), Theme::default());
    let t = Theme {
        font_size: 9999,
        color: "red; background: url(x)".into(),
        font_family: "Inter; } body { display:none".into(),
        align: HAlign::Left,
        bg_dim: 200,
        line_height: f32::NAN,
        ..Theme::default()
    };
    let saved = db.save_theme(&t).unwrap();
    assert_eq!(saved.font_size, 400);
    assert_eq!(saved.color, "#ffffff");
    assert!(!saved.font_family.contains(';') && !saved.font_family.contains('}'));
    assert_eq!(saved.bg_dim, 90);
    assert_eq!(saved.line_height, Theme::default().line_height);
    assert_eq!(db.load_theme().unwrap(), saved);
    // A corrupt stored value falls back to defaults instead of failing.
    db.set_setting("theme", "{not json").unwrap();
    assert_eq!(db.load_theme().unwrap(), Theme::default());
}

#[test]
fn schedules() {
    let db = Db::open_in_memory().unwrap();
    let id = db.save_song(&song("Lagu", "", "satu\ndua")).unwrap();
    let mut s = Schedule {
        id: None,
        name: "Minggu Pagi".into(),
        items: vec![
            ScheduleItem::Song { song_id: id, title: "Lagu".into() },
            ScheduleItem::Text { title: "Info".into(), text: "A\n\nB".into() },
            ScheduleItem::Media { title: "Latar".into(), path: "/x/bg.MP4".into() },
        ],
    };
    let sid = db.save_schedule(&s).unwrap();
    s.id = Some(sid);
    assert_eq!(db.load_schedule(sid).unwrap(), s);
    s.name = "Minggu Sore".into();
    db.save_schedule(&s).unwrap();
    let list = db.list_schedules().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "Minggu Sore");
    assert_eq!(list[0].item_count, 3);

    let p = db.presentation_for(&s.items[0], 4).unwrap();
    assert_eq!(p.slides.len(), 1);
    assert_eq!(db.presentation_for(&s.items[1], 4).unwrap().slides.len(), 2);
    let m = db.presentation_for(&s.items[2], 4).unwrap();
    assert_eq!(m.slides[0].media.as_ref().unwrap().kind, gracebeam_core::model::MediaKind::Video);
    assert!(db.presentation_for(&ScheduleItem::Media { title: "x".into(), path: "a.exe".into() }, 4).is_err());

    // JSON shape used by the frontend
    let json = serde_json::to_value(&s.items[0]).unwrap();
    assert_eq!(json["kind"], "song");
    assert_eq!(json["song_id"], id);

    db.delete_schedule(sid).unwrap();
    assert!(db.list_schedules().unwrap().is_empty());
}
