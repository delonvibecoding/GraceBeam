//! OSIS XML importer. Supports container verses (`<verse osisID>…</verse>`) and
//! milestone verses (`<verse sID/>…<verse eID/>`). Notes and headings are dropped.

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

use crate::bible::{BibleModule, Verse};
use crate::books;
use crate::error::{Error, Result};

fn local(name: &[u8]) -> Vec<u8> {
    name.rsplit(|b| *b == b':').next().unwrap_or(name).to_vec()
}

fn attr(e: &BytesStart, key: &str) -> Result<Option<String>> {
    for a in e.attributes() {
        let a = a?;
        let k = a.key.as_ref();
        if k == key.as_bytes() || local(k) == key.as_bytes() {
            return Ok(Some(a.unescape_value()?.into_owned()));
        }
    }
    Ok(None)
}

/// `Gen.1.1` (or `Gen.1.1 Gen.1.2`) → (book, chapter, verse).
pub fn parse_osis_id(id: &str) -> Option<(u8, u16, u16)> {
    let first = id.split_whitespace().next()?;
    let first = first.split('!').next()?; // drop sub-identifiers like `Gen.1.1!a`
    let mut parts = first.split('.');
    let book = books::by_osis(parts.next()?)?;
    let ch = parts.next()?.parse().ok()?;
    let v = parts.next()?.parse().ok()?;
    Some((book.number, ch, v))
}

struct State {
    current: Option<(u8, u16, u16)>,
    buf: String,
    verses: Vec<Verse>,
}

impl State {
    fn finish(&mut self) {
        if let Some((book, chapter, verse)) = self.current.take() {
            let text = self.buf.split_whitespace().collect::<Vec<_>>().join(" ");
            if !text.is_empty() {
                self.verses.push(Verse { book, chapter, verse, text });
            }
        }
        self.buf.clear();
    }
    fn start(&mut self, id: &str) {
        self.finish();
        self.current = parse_osis_id(id);
    }
}

const SKIP: &[&[u8]] = &[b"note", b"title", b"head", b"reference"];

pub fn parse(xml: &str) -> Result<BibleModule> {
    let mut reader = Reader::from_str(xml);
    let mut m = BibleModule::default();
    let mut st = State { current: None, buf: String::new(), verses: Vec::new() };
    let mut skip = 0usize;
    let mut in_work_title = false;
    let mut in_rights = false;
    let mut in_header = false;
    let mut saw_osis = false;

    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                let name = local(e.name().as_ref());
                match name.as_slice() {
                    b"osis" => saw_osis = true,
                    b"osisText" => {
                        if let Some(w) = attr(&e, "osisIDWork")? {
                            m.info.abbrev = w;
                        }
                        if let Some(l) = attr(&e, "lang")? {
                            m.info.language = l;
                        }
                    }
                    b"header" => in_header = true,
                    b"title" if in_header && m.info.name.is_empty() => in_work_title = true,
                    b"rights" if in_header => in_rights = true,
                    b"verse" => {
                        if let Some(id) = attr(&e, "sID")?.or(attr(&e, "osisID")?) {
                            st.start(&id);
                        }
                    }
                    _ => {
                        if !in_header && SKIP.contains(&name.as_slice()) {
                            skip += 1;
                        }
                    }
                }
            }
            Event::Empty(e) => {
                let name = local(e.name().as_ref());
                match name.as_slice() {
                    b"verse" => {
                        if attr(&e, "eID")?.is_some() {
                            st.finish();
                        } else if let Some(id) = attr(&e, "sID")?.or(attr(&e, "osisID")?) {
                            st.start(&id);
                        }
                    }
                    b"lb" | b"milestone" => st.buf.push(' '),
                    _ => {}
                }
            }
            Event::Text(t) => {
                let s = t.unescape()?;
                if in_work_title {
                    m.info.name.push_str(&s);
                } else if in_rights {
                    m.info.copyright.push_str(&s);
                } else if skip == 0 && st.current.is_some() {
                    st.buf.push_str(&s);
                }
            }
            Event::End(e) => {
                let name = local(e.name().as_ref());
                match name.as_slice() {
                    b"header" => in_header = false,
                    b"title" if in_work_title => in_work_title = false,
                    b"rights" if in_rights => in_rights = false,
                    b"verse" => st.finish(),
                    b"chapter" => st.finish(),
                    _ => {
                        if !in_header && SKIP.contains(&name.as_slice()) {
                            skip = skip.saturating_sub(1);
                        }
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    st.finish();
    if !saw_osis {
        return Err(Error::invalid("Bukan file OSIS"));
    }
    m.info.name = m.info.name.trim().to_string();
    m.info.copyright = m.info.copyright.split_whitespace().collect::<Vec<_>>().join(" ");
    m.verses = st.verses;
    Ok(m)
}
