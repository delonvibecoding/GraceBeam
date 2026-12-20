//! OpenLyrics (open XML song format, <https://openlyrics.org>) import and export.

use quick_xml::events::Event;
use quick_xml::Reader;

use crate::error::{Error, Result};
use crate::model::{Section, Song};
use crate::songs::{label_for, parse_song_text};

fn local(name: &[u8]) -> String {
    let n = name.rsplit(|b| *b == b':').next().unwrap_or(name);
    String::from_utf8_lossy(n).into_owned()
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Parse an OpenLyrics document into a song (without id).
pub fn parse(xml: &str) -> Result<Song> {
    let mut reader = Reader::from_str(xml);
    let mut stack: Vec<String> = Vec::new();
    let mut song = Song::default();
    let mut saw_root = false;
    let mut authors: Vec<String> = Vec::new();

    // Lyrics state
    let mut verse: Option<(String, bool)> = None; // (name, skip because duplicate language)
    let mut blocks: Vec<String> = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    let mut text_buf = String::new();
    let mut comment_depth = 0usize;

    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                let name = local(e.name().as_ref());
                match name.as_str() {
                    "song" => saw_root = true,
                    "verse" => {
                        let mut vname = String::from("v");
                        let mut has_lang = false;
                        for a in e.attributes() {
                            let a = a?;
                            match local(a.key.as_ref()).as_str() {
                                "name" => vname = a.unescape_value()?.trim().to_lowercase(),
                                "lang" => has_lang = true,
                                _ => {}
                            }
                        }
                        let dup = song.sections.iter().any(|s| s.name == vname);
                        verse = Some((vname, dup && has_lang));
                        blocks.clear();
                    }
                    "lines" => {
                        lines.clear();
                        line.clear();
                    }
                    "comment" => comment_depth += 1,
                    _ => {}
                }
                text_buf.clear();
                stack.push(name);
            }
            Event::Empty(e) => {
                if local(e.name().as_ref()) == "br" && stack.last().is_some_and(|_| verse.is_some()) {
                    lines.push(collapse_ws(&line));
                    line.clear();
                }
            }
            Event::Text(t) => {
                let s = t.unescape()?;
                if comment_depth > 0 {
                    continue;
                }
                if stack.iter().any(|n| n == "lines") {
                    line.push_str(&s);
                } else {
                    text_buf.push_str(&s);
                }
            }
            Event::CData(c) => {
                let s = String::from_utf8_lossy(&c).into_owned();
                if stack.iter().any(|n| n == "lines") {
                    line.push_str(&s);
                } else {
                    text_buf.push_str(&s);
                }
            }
            Event::End(e) => {
                let name = local(e.name().as_ref());
                let parent = stack.iter().rev().nth(1).cloned().unwrap_or_default();
                let value = collapse_ws(&text_buf);
                match name.as_str() {
                    "title" if parent == "titles" && song.title.is_empty() => song.title = value,
                    "author" if parent == "authors" && !value.is_empty() => authors.push(value),
                    "copyright" if parent == "properties" => song.copyright = value,
                    "ccliNo" if parent == "properties" => song.ccli = value,
                    "verseOrder" if parent == "properties" => song.verse_order = value.to_lowercase(),
                    "comment" => comment_depth = comment_depth.saturating_sub(1),
                    "lines" => {
                        lines.push(collapse_ws(&line));
                        line.clear();
                        let block: Vec<&str> =
                            lines.iter().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
                        if !block.is_empty() {
                            blocks.push(block.join("\n"));
                        }
                    }
                    "verse" => {
                        if let Some((vname, skip)) = verse.take() {
                            let text = blocks.join("\n\n");
                            if !skip && !text.is_empty() {
                                if let Some(s) = song.sections.iter_mut().find(|s| s.name == vname) {
                                    s.text.push_str("\n\n");
                                    s.text.push_str(&text);
                                } else {
                                    song.sections.push(Section {
                                        label: label_for(&vname),
                                        name: vname,
                                        text,
                                    });
                                }
                            }
                        }
                    }
                    _ => {}
                }
                text_buf.clear();
                stack.pop();
            }
            Event::Eof => break,
            _ => {}
        }
    }

    if !saw_root {
        return Err(Error::invalid("Bukan file OpenLyrics (elemen <song> tidak ada)"));
    }
    if song.sections.is_empty() {
        return Err(Error::invalid("File OpenLyrics tidak berisi lirik"));
    }
    if song.title.is_empty() {
        song.title = "Tanpa judul".into();
    }
    song.author = authors.join(", ");
    Ok(song)
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Export a song as an OpenLyrics 0.9 document.
pub fn export(song: &Song) -> String {
    let mut x = String::new();
    x.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    x.push_str("<song xmlns=\"http://openlyrics.info/namespace/2009/song\" version=\"0.9\" createdIn=\"GraceBeam\">\n");
    x.push_str("  <properties>\n");
    x.push_str(&format!("    <titles><title>{}</title></titles>\n", esc(&song.title)));
    if !song.author.is_empty() {
        x.push_str("    <authors>");
        for a in song.author.split(',').map(str::trim).filter(|a| !a.is_empty()) {
            x.push_str(&format!("<author>{}</author>", esc(a)));
        }
        x.push_str("</authors>\n");
    }
    if !song.copyright.is_empty() {
        x.push_str(&format!("    <copyright>{}</copyright>\n", esc(&song.copyright)));
    }
    if !song.ccli.is_empty() {
        x.push_str(&format!("    <ccliNo>{}</ccliNo>\n", esc(&song.ccli)));
    }
    if !song.verse_order.is_empty() {
        x.push_str(&format!("    <verseOrder>{}</verseOrder>\n", esc(&song.verse_order)));
    }
    x.push_str("  </properties>\n  <lyrics>\n");
    for s in &song.sections {
        x.push_str(&format!("    <verse name=\"{}\">\n", esc(&s.name)));
        for block in s.text.split("\n\n") {
            let lines: Vec<String> = block.lines().map(esc).collect();
            x.push_str(&format!("      <lines>{}</lines>\n", lines.join("<br/>")));
        }
        x.push_str("    </verse>\n");
    }
    x.push_str("  </lyrics>\n</song>\n");
    x
}

/// Plain-text import. Optional metadata lines at the top (`Title:`/`Judul:`, `Author:`/`Penulis:`,
/// `Copyright:`, `CCLI:`, `Order:`/`Urutan:`), then the editor format.
pub fn parse_plain_text(file_stem: &str, text: &str) -> Result<Song> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let mut song = Song { title: file_stem.trim().to_string(), ..Song::default() };
    let mut body_start = 0;
    for (i, line) in text.lines().enumerate() {
        let Some((k, v)) = line.split_once(':') else { break };
        let v = v.trim().to_string();
        match k.trim().to_lowercase().as_str() {
            "title" | "judul" => song.title = v,
            "author" | "penulis" | "pencipta" => song.author = v,
            "copyright" | "hak cipta" => song.copyright = v,
            "ccli" => song.ccli = v,
            "order" | "urutan" => song.verse_order = v.to_lowercase(),
            _ => break,
        }
        body_start = i + 1;
    }
    let body: Vec<&str> = text.lines().skip(body_start).collect();
    let parsed = parse_song_text(&body.join("\n"));
    if parsed.sections.is_empty() {
        return Err(Error::invalid("File teks tidak berisi lirik"));
    }
    if song.verse_order.is_empty() {
        song.verse_order = parsed.order.join(" ");
    }
    song.sections = parsed.sections;
    if song.title.is_empty() {
        song.title = "Tanpa judul".into();
    }
    // Drop order tokens that don't exist so play_order stays meaningful.
    let valid: Vec<String> = song
        .verse_order
        .split_whitespace()
        .filter(|t| song.sections.iter().any(|s| s.name.eq_ignore_ascii_case(t)))
        .map(str::to_string)
        .collect();
    song.verse_order = valid.join(" ");
    Ok(song)
}
