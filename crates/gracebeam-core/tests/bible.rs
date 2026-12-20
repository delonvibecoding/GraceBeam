use gracebeam_core::bible::parse_module;
use gracebeam_core::books;
use gracebeam_core::reference::{parse, Passage};
use gracebeam_core::{osis, zefania, Db, Error};

const KJV: &str = include_str!("../../../samples/bible/kjv-sample.osis.xml");

fn p(book: u8, sc: u16, sv: Option<u16>, ec: u16, ev: Option<u16>) -> Passage {
    Passage { book, start_chapter: sc, start_verse: sv, end_chapter: ec, end_verse: ev }
}

#[test]
fn books_lookup() {
    assert_eq!(books::BOOKS.len(), 66);
    for (i, b) in books::BOOKS.iter().enumerate() {
        assert_eq!(b.number as usize, i + 1);
    }
    let n = |s: &str| books::find(s).map(|b| b.number);
    assert_eq!(n("Yoh"), Some(43));
    assert_eq!(n("John"), Some(43));
    assert_eq!(n("1 Yoh"), Some(62));
    assert_eq!(n("1Kor."), Some(46));
    assert_eq!(n("Mzm"), Some(19));
    assert_eq!(n("Psalm"), Some(19));
    assert_eq!(n("Kidung Agung"), Some(22));
    assert_eq!(n("Kisah"), Some(44));
    assert_eq!(n("Wahyu"), Some(66));
    assert_eq!(n("Why"), Some(66));
    assert_eq!(n("Hakim"), Some(7));
    assert_eq!(n("Ams"), Some(20));
    assert_eq!(n("Am"), Some(30));
    assert_eq!(n("xyz"), None);
    assert_eq!(n("k"), None);
    assert_eq!(books::find("Rm").unwrap().display("id"), "Roma");
    assert_eq!(books::find("Rm").unwrap().display("en"), "Romans");
}

#[test]
fn reference_parsing() {
    assert_eq!(parse("Yoh 3:16").unwrap(), p(43, 3, Some(16), 3, Some(16)));
    assert_eq!(parse("Yoh 3:16-18").unwrap(), p(43, 3, Some(16), 3, Some(18)));
    assert_eq!(parse("Yoh 3:16 – 4:2").unwrap(), p(43, 3, Some(16), 4, Some(2)));
    assert_eq!(parse("Mzm 23").unwrap(), p(19, 23, None, 23, None));
    assert_eq!(parse("1 Kor 13:4-7").unwrap(), p(46, 13, Some(4), 13, Some(7)));
    assert_eq!(parse("Kej 1-2").unwrap(), p(1, 1, None, 2, None));
    assert_eq!(parse("John 3.16").unwrap(), p(43, 3, Some(16), 3, Some(16)));
    assert_eq!(parse("yoh3:16").unwrap(), p(43, 3, Some(16), 3, Some(16)));
    assert_eq!(parse("Yud").unwrap(), p(65, 1, None, 1, None));
    assert!(matches!(parse("Yoh 3:18-16"), Err(Error::Invalid(_))));
    assert!(parse("Nope 3:16").is_err());
    assert!(parse("Yoh 3:x").is_err());
    assert!(parse("Yoh 0:1").is_err());
    assert_eq!(parse("Yoh 3:16-18").unwrap().display("id"), "Yohanes 3:16-18");
    assert_eq!(parse("Mzm 23").unwrap().display("en"), "Psalms 23");
    assert_eq!(parse("Yoh 3:16-4:2").unwrap().display("id"), "Yohanes 3:16-4:2");
}

#[test]
fn osis_container_sample() {
    let m = osis::parse(KJV).unwrap();
    assert_eq!(m.info.abbrev, "KJV");
    assert_eq!(m.info.language, "en");
    assert_eq!(m.info.name, "King James Version (sample)");
    assert!(m.info.copyright.contains("Public domain"));
    assert_eq!(m.verses.len(), 5 + 6 + 2 + 4);
    let ps1 = m.verses.iter().find(|v| v.book == 19 && v.verse == 1).unwrap();
    assert_eq!(ps1.text, "The LORD is my shepherd; I shall not want.");
}

#[test]
fn osis_milestones_notes_and_entities() {
    let xml = r#"<osis><osisText osisIDWork="TST" xml:lang="id"><header><work><title>Uji</title></work></header>
      <div type="book" osisID="John"><chapter osisID="John.1">
      <title>Judul perikop</title>
      <p><verse sID="John.1.1" osisID="John.1.1"/>Pada mulanya <note>catatan</note>adalah Firman &amp; Firman itu<verse eID="John.1.1"/>
      <verse sID="John.1.2" osisID="John.1.2"/>Ia pada mulanya</p><p> bersama-sama dengan Allah.<verse eID="John.1.2"/></p>
      <verse osisID="John.1.3 John.1.4">Gabungan <w lemma="x">ayat</w>.</verse>
      </chapter></div></osisText></osis>"#;
    let m = osis::parse(xml).unwrap();
    assert_eq!(m.info.name, "Uji");
    assert_eq!(m.verses.len(), 3);
    assert_eq!(m.verses[0].text, "Pada mulanya adalah Firman & Firman itu");
    assert_eq!(m.verses[1].text, "Ia pada mulanya bersama-sama dengan Allah.");
    assert_eq!((m.verses[2].verse, m.verses[2].text.as_str()), (3, "Gabungan ayat."));
    assert!(osis::parse("<foo/>").is_err());
    assert_eq!(osis::parse_osis_id("Gen.1.1!a"), Some((1, 1, 1)));
    assert_eq!(osis::parse_osis_id("Nope.1.1"), None);
}

#[test]
fn zefania() {
    let xml = r#"<?xml version="1.0"?><XMLBIBLE biblename="Contoh Zefania">
      <INFORMATION><title>Ignored because biblename exists</title><identifier>CZ</identifier><language>IND</language><rights>Domain publik</rights></INFORMATION>
      <BIBLEBOOK bnumber="43" bname="Yohanes"><CHAPTER cnumber="3">
        <VERS vnumber="16">Karena begitu <STYLE css="x">besar</STYLE> kasih<NOTE>n</NOTE> Allah<BR/>akan dunia ini</VERS>
        <VERS vnumber="17">Ayat tujuh belas</VERS>
      </CHAPTER></BIBLEBOOK>
      <BIBLEBOOK bnumber="70"><CHAPTER cnumber="1"><VERS vnumber="1">apokrif dilewati</VERS></CHAPTER></BIBLEBOOK>
    </XMLBIBLE>"#;
    let m = zefania::parse(xml).unwrap();
    assert_eq!(m.info.name, "Contoh Zefania");
    assert_eq!(m.info.abbrev, "CZ");
    assert_eq!(m.info.language, "IND");
    assert_eq!(m.verses.len(), 2);
    assert_eq!(m.verses[0].text, "Karena begitu besar kasih Allah akan dunia ini");
    let auto = parse_module(xml, "fallback").unwrap();
    assert_eq!(auto.verses.len(), 2);
    assert!(parse_module("<html/>", "x").is_err());
}

#[test]
fn store_lookup_and_search() {
    let db = Db::open_in_memory().unwrap();
    let m = parse_module(KJV, "kjv").unwrap();
    let id = db.import_bible(&m).unwrap();
    assert!(matches!(db.import_bible(&m), Err(Error::Invalid(_))), "duplicate abbreviation rejected");
    let list = db.list_bibles().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].verse_count, 17);

    let pres = db.bible_presentation(id, "Ps 23:1-3").unwrap();
    assert_eq!(pres.title, "Mazmur 23:1-3 (KJV)");
    assert_eq!(pres.slides.len(), 3);
    assert_eq!(pres.slides[0].label, "Mazmur 23:1");
    assert_eq!(pres.slides[0].footer, "Mazmur 23:1 (KJV)");
    assert_eq!(db.bible_presentation(id, "Mzm 23").unwrap().slides.len(), 6);
    assert_eq!(db.bible_presentation(id, "Yoh 3:16").unwrap().slides.len(), 1);
    assert!(matches!(db.bible_presentation(id, "Rev 1:1"), Err(Error::NotFound(_))));

    let hits = db.search_bible(id, "shepherd", 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].reference, "Mazmur 23:1");
    assert_eq!(db.search_bible(id, "charity", 10).unwrap().len(), 1);
    assert!(db.search_bible(id, "  ", 10).unwrap().is_empty());

    db.delete_bible(id).unwrap();
    assert!(db.list_bibles().unwrap().is_empty());
    // FTS index cleaned up by the delete trigger
    let id2 = db.import_bible(&m).unwrap();
    assert_eq!(db.search_bible(id2, "shepherd", 10).unwrap().len(), 1);
}
