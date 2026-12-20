use gracebeam_core::model::{Section, Song};
use gracebeam_core::songs::*;

fn sec(name: &str, text: &str) -> Section {
    Section { name: name.into(), label: label_for(name), text: text.into() }
}

#[test]
fn labels_and_codes() {
    assert_eq!(label_for("v1"), "Bait 1");
    assert_eq!(label_for("c"), "Reff");
    assert_eq!(label_for("c2"), "Reff 2");
    assert_eq!(label_for("p"), "Pra-reff");
    assert_eq!(label_for("e"), "Penutup");
    assert_eq!(code_for_label("Pra-Reff"), "p");
    assert_eq!(code_for_label("Lainnya"), "o");
    assert_eq!(label_for("b"), "Bridge");
    assert_eq!(code_for_label("Verse 2"), "v2");
    assert_eq!(code_for_label("Reff"), "c");
    assert_eq!(code_for_label("Pre Chorus"), "p");
    assert_eq!(code_for_label("Pre-Chorus"), "p");
    assert_eq!(code_for_label("Bait 3"), "v3");
    assert_eq!(code_for_label("Outro"), "e");
    assert_eq!(code_for_label("Something"), "o");
}

#[test]
fn parse_headers_and_repeats() {
    let text = "[Verse 1]\na\nb\n\n[Chorus]\nc1\nc2\n\n[Verse 2]\nd\n\n[Chorus]\n\n[Reff]\nc1\nc2\n";
    let p = parse_song_text(text);
    assert_eq!(p.sections.len(), 3);
    assert_eq!(p.sections[0], sec("v1", "a\nb"));
    assert_eq!(p.sections[1], sec("c", "c1\nc2"));
    assert_eq!(p.sections[2], sec("v2", "d"));
    assert_eq!(p.order, vec!["v1", "c", "v2", "c", "c"]);
}

#[test]
fn parse_headerless_stanzas_become_verses() {
    let p = parse_song_text("line one\nline two\n\n\nline three\r\nline four\n");
    assert_eq!(p.sections.len(), 2);
    assert_eq!(p.sections[0], sec("v1", "line one\nline two"));
    assert_eq!(p.sections[1], sec("v2", "line three\nline four"));
    assert!(p.order.is_empty(), "natural order is not stored");
}

#[test]
fn parse_conflicting_repeat_gets_unique_code() {
    let p = parse_song_text("[Chorus]\nfirst\n\n[Chorus]\nsecond\n");
    assert_eq!(p.sections.len(), 2);
    assert_eq!(p.sections[1].name, "c_2");
    assert_eq!(p.sections[1].label, "Reff (2)");
}

#[test]
fn parse_unnumbered_verse_headers() {
    let p = parse_song_text("[Verse]\na\n\n[Verse]\nb\n");
    let names: Vec<_> = p.sections.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["v1", "v2"]);
}

#[test]
fn blank_lines_inside_section_are_kept_once() {
    let p = parse_song_text("[Bridge]\na\n\n\n\nb\n");
    assert_eq!(p.sections[0].text, "a\n\nb");
}

#[test]
fn text_roundtrip() {
    let song = Song {
        title: "T".into(),
        sections: vec![sec("v1", "a\nb"), sec("c", "c\n\nd"), sec("b", "e")],
        ..Song::default()
    };
    let text = song_to_text(&song);
    assert_eq!(parse_song_text(&text).sections, song.sections);
}

#[test]
fn balanced_chunking() {
    let l = ["1", "2", "3", "4", "5"];
    let c = balanced_chunks(&l, 4);
    assert_eq!(c, vec![vec!["1", "2", "3"], vec!["4", "5"]]);
    assert_eq!(balanced_chunks(&l, 0).len(), 1);
    assert_eq!(balanced_chunks(&l, 5).len(), 1);
    assert_eq!(balanced_chunks(&l, 2), vec![vec!["1", "2"], vec!["3", "4"], vec!["5"]]);
    assert!(balanced_chunks(&[], 4).is_empty());
}

#[test]
fn slides_follow_verse_order_and_split() {
    let song = Song {
        title: "Song".into(),
        author: "Someone".into(),
        verse_order: "V1 c v2 C bogus".into(),
        sections: vec![sec("v1", "a\nb\nc\nd\ne"), sec("v2", "f"), sec("c", "g\n\nh")],
        ..Song::default()
    };
    let s = song_slides(&song, 4);
    let labels: Vec<_> = s.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Bait 1 (1/2)",
            "Bait 1 (2/2)",
            "Reff (1/2)",
            "Reff (2/2)",
            "Bait 2",
            "Reff (1/2)",
            "Reff (2/2)"
        ]
    );
    assert_eq!(s[0].text, "a\nb\nc");
    assert_eq!(s[1].text, "d\ne");
    assert_eq!(s[0].footer, "Song (Someone)");
}

#[test]
fn footer_copyright_formats() {
    let mut song = Song { title: "T".into(), copyright: "2020 Penerbit".into(), ccli: "77".into(), sections: vec![sec("v1", "a")], ..Song::default() };
    assert_eq!(song_slides(&song, 4)[0].footer, "T. © 2020 Penerbit. CCLI 77");
    song.copyright = "Public domain (1873)".into();
    song.ccli.clear();
    assert_eq!(song_slides(&song, 4)[0].footer, "T. Public domain (1873)");
}

#[test]
fn slides_fall_back_to_stored_order() {
    let song = Song { title: "x".into(), verse_order: "nothing here".into(), sections: vec![sec("v1", "a"), sec("c", "b")], ..Song::default() };
    assert_eq!(song_slides(&song, 4).len(), 2);
}

#[test]
fn editor_explicit_order_wins() {
    let s = song_from_editor(None, " T ", "", "", "", "c  v1", "[Verse 1]\na\n\n[Chorus]\nb\n\n[Chorus]");
    assert_eq!(s.title, "T");
    assert_eq!(s.verse_order, "c v1");
    let s = song_from_editor(None, "T", "", "", "", "", "[Verse 1]\na\n\n[Chorus]\nb\n\n[Chorus]");
    assert_eq!(s.verse_order, "v1 c c");
}

#[test]
fn text_items_split_on_blank_lines() {
    let p = text_presentation("Pengumuman", "Satu\nDua\n\nTiga", 4);
    assert_eq!(p.slides.len(), 2);
    assert_eq!(p.slides[1].label, "Slide 2");
    assert!(text_presentation("x", " \n\n ", 4).slides.is_empty());
}

#[test]
fn first_line_skips_headers() {
    assert_eq!(first_line("\n[Verse 1]\n  Hello world \n"), "Hello world");
}
