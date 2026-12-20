use gracebeam_core::live::{LiveState, Mode};
use gracebeam_core::model::{Presentation, Slide};
use gracebeam_core::openlyrics;
use gracebeam_core::songs::song_slides;
use gracebeam_core::Db;

const AMAZING: &str = include_str!("../../../samples/songs/amazing-grace.xml");
const BLESSED: &str = include_str!("../../../samples/songs/blessed-assurance.txt");
const HOLY: &str = include_str!("../../../samples/songs/holy-holy-holy.txt");

#[test]
fn openlyrics_sample() {
    let s = openlyrics::parse(AMAZING).unwrap();
    assert_eq!(s.title, "Amazing Grace");
    assert_eq!(s.author, "John Newton");
    assert_eq!(s.verse_order, "v1 v2 v3 v4 v5");
    assert_eq!(s.sections.len(), 5);
    assert_eq!(s.sections[0].text.lines().count(), 4);
    assert!(s.sections[1].text.starts_with("'Twas grace"));
}

#[test]
fn openlyrics_pretty_printed_chords_comments_and_languages() {
    let xml = r#"<song xmlns="http://openlyrics.info/namespace/2009/song"><properties>
      <titles><title>Satu</title><title>Alternate</title></titles>
      <authors><author>A</author><author type="music">B</author></authors>
      <ccliNo>123</ccliNo><verseOrder>V1 C</verseOrder></properties>
      <lyrics>
        <verse name="v1" lang="id"><lines>
            <chord name="D"/>Baris   satu<br/>
            Baris <comment>diam</comment>dua &amp; <tag name="x">tiga</tag>
          </lines><lines>Bagian kedua</lines></verse>
        <verse name="v1" lang="en"><lines>English line</lines></verse>
        <verse name="c"><lines><![CDATA[Reff <b>]]></lines></verse>
      </lyrics></song>"#;
    let s = openlyrics::parse(xml).unwrap();
    assert_eq!(s.title, "Satu");
    assert_eq!(s.author, "A, B");
    assert_eq!(s.ccli, "123");
    assert_eq!(s.verse_order, "v1 c");
    assert_eq!(s.sections.len(), 2);
    assert_eq!(s.sections[0].text, "Baris satu\nBaris dua & tiga\n\nBagian kedua");
    assert_eq!(s.sections[1].text, "Reff <b>");
    assert!(openlyrics::parse("<notasong/>").is_err());
    assert!(openlyrics::parse("<song><lyrics/></song>").is_err());
}

#[test]
fn openlyrics_export_roundtrip() {
    let s = openlyrics::parse(AMAZING).unwrap();
    let xml = openlyrics::export(&s);
    let back = openlyrics::parse(&xml).unwrap();
    assert_eq!(back, s);
}

#[test]
fn plain_text_samples() {
    let s = openlyrics::parse_plain_text("file-name", BLESSED).unwrap();
    assert_eq!(s.title, "Blessed Assurance");
    assert_eq!(s.author, "Fanny Crosby");
    assert_eq!(s.verse_order, "v1 c v2 c v3 c");
    assert_eq!(song_slides(&s, 4).len(), 6);

    let h = openlyrics::parse_plain_text("x", HOLY).unwrap();
    assert_eq!(h.sections.len(), 4);
    assert!(h.verse_order.is_empty());

    let plain = openlyrics::parse_plain_text("Nama File", "baris\nbaris dua").unwrap();
    assert_eq!(plain.title, "Nama File");
    assert!(openlyrics::parse_plain_text("x", "Title: Only meta\n").is_err());
}

#[test]
fn samples_import_into_db() {
    let db = Db::open_in_memory().unwrap();
    for s in [
        openlyrics::parse(AMAZING).unwrap(),
        openlyrics::parse_plain_text("x", BLESSED).unwrap(),
        openlyrics::parse_plain_text("x", HOLY).unwrap(),
    ] {
        db.save_song(&s).unwrap();
    }
    assert_eq!(db.song_count().unwrap(), 3);
    assert_eq!(db.search_songs("story song", 5).unwrap()[0].title, "Blessed Assurance");
}

fn pres(n: usize) -> Presentation {
    Presentation {
        title: "P".into(),
        slides: (0..n).map(|i| Slide { label: format!("S{i}"), text: format!("t{i}"), ..Slide::default() }).collect(),
    }
}

#[test]
fn live_state_navigation_and_modes() {
    let mut l = LiveState::new();
    let f0 = l.frame();
    assert_eq!(f0.index, None);
    assert_eq!(f0.mode, Mode::Normal);
    assert!(l.next_slide().is_none(), "no presentation yet");

    let f = l.go_live(pres(3), 10);
    assert_eq!(f.index, Some(2), "index clamped");
    assert_eq!(f.count, 3);
    assert!(f.seq > f0.seq);
    assert!(l.next_slide().is_none(), "already at end");
    assert_eq!(l.prev_slide().unwrap().text, "t1");
    assert_eq!(l.goto(0).unwrap().label, "S0");
    assert!(l.prev_slide().is_none(), "already at start");
    assert!(l.goto(0).is_none(), "same slide is a no-op");
    assert!(l.goto(99).is_none());

    assert_eq!(l.toggle(Mode::Black).mode, Mode::Black);
    assert_eq!(l.toggle(Mode::Clear).mode, Mode::Clear, "switching modes");
    assert_eq!(l.toggle(Mode::Clear).mode, Mode::Normal, "toggle off");
    l.set_mode(Mode::Logo);
    let f = l.go_live(pres(2), 0);
    assert_eq!(f.mode, Mode::Logo, "mode survives go_live");

    let s1 = l.touch().seq;
    let f = l.unload();
    assert!(f.seq > s1);
    assert_eq!(f.index, None);
    assert_eq!(f.count, 0);

    let f = l.go_live(Presentation::default(), 0);
    assert_eq!(f.index, None, "empty presentation shows nothing");
}

#[test]
fn live_frame_json_shape() {
    let mut l = LiveState::new();
    let f = l.go_live(pres(1), 0);
    let v = serde_json::to_value(&f).unwrap();
    assert_eq!(v["mode"], "normal");
    assert_eq!(v["index"], 0);
    assert!(v["media"].is_null());
}
