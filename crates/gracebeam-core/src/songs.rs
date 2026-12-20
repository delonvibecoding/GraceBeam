//! Song text format, section naming and slide splitting.
//!
//! Editor format:
//!
//! ```text
//! [Verse 1]
//! first line
//! second line
//!
//! [Chorus]
//! ...
//! ```

use serde::{Deserialize, Serialize};

use crate::model::{Presentation, Section, Slide, Song};

/// Map a section code (`v1`, `c`, `b`...) to a display label.
pub fn label_for(name: &str) -> String {
    let name = name.trim().to_ascii_lowercase();
    let (kind, num) = split_code(&name);
    let base = match kind {
        "v" => "Bait",
        "c" => "Reff",
        "p" => "Pra-reff",
        "b" => "Bridge",
        "i" => "Intro",
        "e" => "Penutup",
        "t" => "Tag",
        _ => "Lainnya",
    };
    match num {
        Some(n) => format!("{base} {n}"),
        None => base.to_string(),
    }
}

fn split_code(name: &str) -> (&str, Option<&str>) {
    let idx = name.find(|c: char| c.is_ascii_digit()).unwrap_or(name.len());
    let (k, n) = name.split_at(idx);
    let n = n.trim_start_matches(['_', '-']);
    (k, if n.is_empty() { None } else { Some(n) })
}

/// Map a header label (`Verse 1`, `Reff`, `Chorus 2`, `Pre Chorus`) to a section code.
pub fn code_for_label(label: &str) -> String {
    let lower = label.trim().to_lowercase();
    let digits: String = lower.chars().filter(|c| c.is_ascii_digit()).collect();
    let words: String = lower.chars().filter(|c| c.is_alphabetic()).collect();
    let kind = match words.as_str() {
        "v" | "verse" | "vs" | "bait" | "ayat" | "stanza" => "v",
        "c" | "chorus" | "reff" | "ref" | "refrain" | "reffrein" | "korus" => "c",
        "p" | "pc" | "prechorus" | "prereff" | "preref" | "prareff" | "praref" | "prachorus" => "p",
        "b" | "bridge" | "jembatan" => "b",
        "i" | "intro" => "i",
        "e" | "ending" | "outro" | "coda" | "penutup" => "e",
        "t" | "tag" => "t",
        "o" | "other" | "lainnya" => "o",
        _ => "o",
    };
    format!("{kind}{digits}")
}

/// Result of parsing the editor text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedSong {
    pub sections: Vec<Section>,
    /// Order implied by repeated headers. Empty when it equals the section order.
    pub order: Vec<String>,
}

fn header_of(line: &str) -> Option<&str> {
    let t = line.trim();
    if t.len() >= 3 && t.starts_with('[') && t.ends_with(']') {
        let inner = t[1..t.len() - 1].trim();
        if !inner.is_empty() {
            return Some(inner);
        }
    }
    None
}

fn tidy(lines: &[&str]) -> String {
    // Trim trailing spaces, collapse runs of blank lines to one, drop leading/trailing blanks.
    let mut out: Vec<&str> = Vec::new();
    for l in lines {
        let l = l.trim_end();
        if l.trim().is_empty() {
            if out.last().is_some_and(|p| !p.is_empty()) {
                out.push("");
            }
        } else {
            out.push(l);
        }
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

/// Parse editor text into sections.
///
/// * Text before the first header is split into stanzas by blank lines, each becoming `Verse n`.
/// * A header repeated with no text, or with the same text, is a repeat: it is added to the order.
/// * A header repeated with different text gets a unique code (`c`, then `c_2`...).
pub fn parse_song_text(text: &str) -> ParsedSong {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut blocks: Vec<(Option<String>, Vec<&str>)> = vec![(None, Vec::new())];
    for line in text.lines() {
        if let Some(h) = header_of(line) {
            blocks.push((Some(h.to_string()), Vec::new()));
        } else if let Some(last) = blocks.last_mut() {
            last.1.push(line);
        }
    }

    let mut sections: Vec<Section> = Vec::new();
    let mut order: Vec<String> = Vec::new();
    let mut verse_no = 0u32;

    let add = |sections: &mut Vec<Section>, order: &mut Vec<String>, code: String, label: String, body: String| {
        // Repeat of an existing section?
        if let Some(existing) = sections.iter().find(|s| s.name == code) {
            if body.is_empty() || existing.text == body {
                order.push(existing.name.clone());
                return;
            }
            let mut n = 2;
            while sections.iter().any(|s| s.name == format!("{code}_{n}")) {
                n += 1;
            }
            let name = format!("{code}_{n}");
            order.push(name.clone());
            sections.push(Section { name, label: format!("{label} ({n})"), text: body });
            return;
        }
        if body.is_empty() {
            return;
        }
        order.push(code.clone());
        sections.push(Section { name: code, label, text: body });
    };

    for (header, lines) in blocks {
        match header {
            None => {
                // Headerless text: one verse per stanza.
                let body = tidy(&lines);
                for stanza in body.split("\n\n").filter(|s| !s.trim().is_empty()) {
                    verse_no += 1;
                    let code = format!("v{verse_no}");
                    add(&mut sections, &mut order, code.clone(), label_for(&code), stanza.to_string());
                }
            }
            Some(h) => {
                let mut code = code_for_label(&h);
                if code == "v" {
                    verse_no += 1;
                    code = format!("v{verse_no}");
                } else if let Some(n) = code.strip_prefix('v').and_then(|n| n.parse::<u32>().ok()) {
                    verse_no = verse_no.max(n);
                }
                let label = if code.starts_with('o') { h.clone() } else { label_for(&code) };
                add(&mut sections, &mut order, code, label, tidy(&lines));
            }
        }
    }

    let natural: Vec<String> = sections.iter().map(|s| s.name.clone()).collect();
    if order == natural {
        order.clear();
    }
    ParsedSong { sections, order }
}

/// Serialize sections back to editor text (stored order, no repeats).
pub fn song_to_text(song: &Song) -> String {
    song.sections
        .iter()
        .map(|s| format!("[{}]\n{}", s.label, s.text))
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Build a song from editor fields. An explicit `verse_order` wins over repeats in the text.
pub fn song_from_editor(
    id: Option<i64>,
    title: &str,
    author: &str,
    copyright: &str,
    ccli: &str,
    verse_order: &str,
    text: &str,
) -> Song {
    let parsed = parse_song_text(text);
    let verse_order = if verse_order.trim().is_empty() {
        parsed.order.join(" ")
    } else {
        verse_order.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    Song {
        id,
        title: title.trim().to_string(),
        author: author.trim().to_string(),
        copyright: copyright.trim().to_string(),
        ccli: ccli.trim().to_string(),
        verse_order,
        sections: parsed.sections,
    }
}

/// Resolve the play order: tokens from `verse_order` that match a section (case-insensitive),
/// falling back to the stored order when nothing matches.
pub fn play_order(song: &Song) -> Vec<&Section> {
    let ordered: Vec<&Section> = song
        .verse_order
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|t| !t.is_empty())
        .filter_map(|t| song.sections.iter().find(|s| s.name.eq_ignore_ascii_case(t)))
        .collect();
    if ordered.is_empty() {
        song.sections.iter().collect()
    } else {
        ordered
    }
}

/// Split `lines` into chunks of at most `max` lines, balanced (5 lines, max 4 → 3 + 2).
pub fn balanced_chunks<'a>(lines: &[&'a str], max: usize) -> Vec<Vec<&'a str>> {
    if lines.is_empty() {
        return Vec::new();
    }
    if max == 0 || lines.len() <= max {
        return vec![lines.to_vec()];
    }
    let n = lines.len().div_ceil(max);
    let size = lines.len().div_ceil(n);
    lines.chunks(size).map(|c| c.to_vec()).collect()
}

/// Turn a song into slides. Blank lines inside a section force a new slide;
/// long stanzas are split to at most `max_lines` lines (0 = no limit).
pub fn song_slides(song: &Song, max_lines: usize) -> Vec<Slide> {
    let mut slides = Vec::new();
    for section in play_order(song) {
        let mut parts: Vec<Vec<&str>> = Vec::new();
        for stanza in section.text.split("\n\n") {
            let lines: Vec<&str> = stanza.lines().filter(|l| !l.trim().is_empty()).collect();
            parts.extend(balanced_chunks(&lines, max_lines));
        }
        let total = parts.len();
        for (i, p) in parts.into_iter().enumerate() {
            let label = if total > 1 {
                format!("{} ({}/{})", section.label, i + 1, total)
            } else {
                section.label.clone()
            };
            slides.push(Slide {
                label,
                text: p.join("\n"),
                footer: song_footer(song),
                media: None,
            });
        }
    }
    slides
}

fn song_footer(song: &Song) -> String {
    let mut parts = vec![if song.author.is_empty() {
        song.title.clone()
    } else {
        format!("{} ({})", song.title, song.author)
    }];
    let c = song.copyright.trim_start_matches('©').trim();
    if !c.is_empty() {
        let lower = c.to_lowercase();
        if lower.starts_with("public domain") || lower.starts_with("domain publik") {
            parts.push(c.to_string());
        } else {
            parts.push(format!("© {c}"));
        }
    }
    if !song.ccli.is_empty() {
        parts.push(format!("CCLI {}", song.ccli));
    }
    parts.join(". ")
}

pub fn song_presentation(song: &Song, max_lines: usize) -> Presentation {
    Presentation { title: song.title.clone(), slides: song_slides(song, max_lines) }
}

/// Free text item: each blank-line separated block becomes a slide.
pub fn text_presentation(title: &str, text: &str, max_lines: usize) -> Presentation {
    let text = text.replace("\r\n", "\n");
    let mut slides = Vec::new();
    for block in text.split("\n\n") {
        let lines: Vec<&str> = block.lines().map(str::trim_end).filter(|l| !l.trim().is_empty()).collect();
        for chunk in balanced_chunks(&lines, max_lines) {
            slides.push(Slide {
                label: format!("Slide {}", slides.len() + 1),
                text: chunk.join("\n"),
                footer: String::new(),
                media: None,
            });
        }
    }
    Presentation { title: title.to_string(), slides }
}

pub fn first_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && header_of(l).is_none())
        .unwrap_or("")
        .chars()
        .take(80)
        .collect()
}
