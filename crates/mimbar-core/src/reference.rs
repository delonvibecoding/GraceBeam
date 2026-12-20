//! Bible reference parsing: `Yoh 3:16-18`, `1 Kor 13:4-7`, `Mzm 23`, `Yoh 3:16-4:2`, `Kej 1-2`.

use serde::{Deserialize, Serialize};

use crate::books::{self, Book};
use crate::error::{Error, Result};

/// A contiguous passage. `None` verses mean "start of chapter" / "end of chapter".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passage {
    pub book: u8,
    pub start_chapter: u16,
    pub start_verse: Option<u16>,
    pub end_chapter: u16,
    pub end_verse: Option<u16>,
}

impl Passage {
    pub fn book(&self) -> &'static Book {
        books::by_number(self.book).expect("valid book number")
    }

    /// Lower and upper bounds as (chapter, verse) pairs, inclusive.
    pub fn bounds(&self) -> ((u16, u16), (u16, u16)) {
        (
            (self.start_chapter, self.start_verse.unwrap_or(0)),
            (self.end_chapter, self.end_verse.unwrap_or(u16::MAX)),
        )
    }

    /// Human form, e.g. `Yohanes 3:16-18`.
    pub fn display(&self, language: &str) -> String {
        let name = self.book().display(language);
        let sc = self.start_chapter;
        let ec = self.end_chapter;
        match (self.start_verse, self.end_verse) {
            (None, None) if sc == ec => format!("{name} {sc}"),
            (None, None) => format!("{name} {sc}-{ec}"),
            (Some(sv), Some(ev)) if sc == ec && sv == ev => format!("{name} {sc}:{sv}"),
            (Some(sv), Some(ev)) if sc == ec => format!("{name} {sc}:{sv}-{ev}"),
            (Some(sv), Some(ev)) => format!("{name} {sc}:{sv}-{ec}:{ev}"),
            (Some(sv), None) => format!("{name} {sc}:{sv}-{ec}"),
            (None, Some(ev)) => format!("{name} {sc}-{ec}:{ev}"),
        }
    }
}

fn err(input: &str) -> Error {
    Error::invalid(format!(
        "Referensi \"{}\" tidak dikenali. Contoh: Yoh 3:16, Mzm 23, 1 Kor 13:4-7",
        input.trim()
    ))
}

/// Parse `chapter[:verse]` with `:` or `.` as separator.
fn chap_verse(s: &str) -> Option<(u16, Option<u16>)> {
    let s = s.trim();
    match s.split_once([':', '.']) {
        Some((c, v)) => Some((num(c)?, Some(num(v)?))),
        None => Some((num(s)?, None)),
    }
}

fn num(s: &str) -> Option<u16> {
    let s = s.trim();
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok().filter(|n| *n > 0)
}

pub fn parse(input: &str) -> Result<Passage> {
    let s = input.trim();
    // The book name ends where the first digit appears after at least one letter.
    let mut seen_letter = false;
    let mut split = None;
    for (i, c) in s.char_indices() {
        if c.is_alphabetic() {
            seen_letter = true;
        } else if c.is_ascii_digit() && seen_letter {
            split = Some(i);
            break;
        }
    }
    let (book_part, rest) = match split {
        Some(i) => s.split_at(i),
        None => (s, ""),
    };
    let book = books::find(book_part).ok_or_else(|| err(input))?;
    let rest: String = rest.chars().filter(|c| !c.is_whitespace()).collect();
    let rest = rest.replace(['–', '—'], "-");
    if rest.is_empty() {
        return Ok(Passage { book: book.number, start_chapter: 1, start_verse: None, end_chapter: 1, end_verse: None });
    }

    let (a, b) = match rest.split_once('-') {
        Some((a, b)) => (a, Some(b)),
        None => (rest.as_str(), None),
    };
    let (sc, sv) = chap_verse(a).ok_or_else(|| err(input))?;
    let (ec, ev) = match b {
        None => (sc, sv),
        Some(b) => {
            let (x, y) = chap_verse(b).ok_or_else(|| err(input))?;
            match (sv, y) {
                // 3:16-18 → verse range in the same chapter
                (Some(_), None) => (sc, Some(x)),
                // 3:16-4:2 or 3-4:2
                (_, Some(v)) => (x, Some(v)),
                // 3-4 → chapter range
                (None, None) => (x, None),
            }
        }
    };
    let p = Passage { book: book.number, start_chapter: sc, start_verse: sv, end_chapter: ec, end_verse: ev };
    let ((c1, v1), (c2, v2)) = p.bounds();
    if (c2, v2) < (c1, v1) {
        return Err(Error::invalid(format!("Rentang \"{}\" terbalik", input.trim())));
    }
    Ok(p)
}
