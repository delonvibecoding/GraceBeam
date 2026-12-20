//! Zefania XML importer (`<XMLBIBLE><BIBLEBOOK bnumber><CHAPTER cnumber><VERS vnumber>`).

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

use crate::bible::{BibleModule, Verse};
use crate::error::{Error, Result};

fn attr(e: &BytesStart, key: &str) -> Result<Option<String>> {
    for a in e.attributes() {
        let a = a?;
        if a.key.as_ref().eq_ignore_ascii_case(key.as_bytes()) {
            return Ok(Some(a.unescape_value()?.into_owned()));
        }
    }
    Ok(None)
}

pub fn parse(xml: &str) -> Result<BibleModule> {
    let mut reader = Reader::from_str(xml);
    let mut m = BibleModule::default();
    let mut saw_root = false;
    let mut book: Option<u8> = None;
    let mut chapter: Option<u16> = None;
    let mut verse: Option<u16> = None;
    let mut buf = String::new();
    let mut skip = 0usize;
    let mut info_field: Option<String> = None;
    let mut info_text = String::new();
    let mut in_info = false;

    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_ascii_uppercase();
                match name.as_str() {
                    "XMLBIBLE" => {
                        saw_root = true;
                        if let Some(n) = attr(&e, "biblename")? {
                            m.info.name = n;
                        }
                    }
                    "INFORMATION" => in_info = true,
                    "BIBLEBOOK" => {
                        book = attr(&e, "bnumber")?.and_then(|n| n.trim().parse().ok()).filter(|n| (1..=66).contains(n));
                    }
                    "CHAPTER" => chapter = attr(&e, "cnumber")?.and_then(|n| n.trim().parse().ok()),
                    "VERS" => {
                        verse = attr(&e, "vnumber")?.and_then(|n| n.trim().parse().ok());
                        buf.clear();
                    }
                    "NOTE" | "XREF" | "DIV" | "CAPTION" => skip += 1,
                    other if in_info => {
                        info_field = Some(other.to_string());
                        info_text.clear();
                    }
                    _ => {}
                }
            }
            Event::Empty(e) => {
                if e.name().as_ref().eq_ignore_ascii_case(b"BR") {
                    buf.push(' ');
                }
            }
            Event::Text(t) => {
                let s = t.unescape()?;
                if info_field.is_some() {
                    info_text.push_str(&s);
                } else if verse.is_some() && skip == 0 {
                    buf.push_str(&s);
                }
            }
            Event::End(e) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_ascii_uppercase();
                match name.as_str() {
                    "INFORMATION" => in_info = false,
                    "VERS" => {
                        if let (Some(b), Some(c), Some(v)) = (book, chapter, verse.take()) {
                            let text = buf.split_whitespace().collect::<Vec<_>>().join(" ");
                            if !text.is_empty() {
                                m.verses.push(Verse { book: b, chapter: c, verse: v, text });
                            }
                        }
                        buf.clear();
                    }
                    "NOTE" | "XREF" | "DIV" | "CAPTION" => skip = skip.saturating_sub(1),
                    "BIBLEBOOK" => book = None,
                    "CHAPTER" => chapter = None,
                    other if info_field.as_deref() == Some(other) => {
                        let v = info_text.split_whitespace().collect::<Vec<_>>().join(" ");
                        match other {
                            "TITLE" if m.info.name.is_empty() => m.info.name = v,
                            "IDENTIFIER" => m.info.abbrev = v,
                            "LANGUAGE" => m.info.language = v,
                            "RIGHTS" => m.info.copyright = v,
                            _ => {}
                        }
                        info_field = None;
                    }
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !saw_root {
        return Err(Error::invalid("Bukan file Zefania XML"));
    }
    Ok(m)
}
