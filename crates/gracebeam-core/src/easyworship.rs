//! Import songs from an EasyWorship 6/7 song library.
//!
//! EasyWorship 6 and 7 keep their song library in SQLite files: `Songs.db` (titles, authors,
//! copyright) and `SongWords.db` (lyrics stored as RTF). This module only *reads* those files,
//! opened read-only, so the user's EasyWorship data is never changed.
//!
//! The table layout is detected at run time (table and column names are looked up, not
//! hard-coded positions), because it is not publicly documented and may differ between
//! versions. Older EasyWorship versions (2009 and earlier) use a different, non-SQLite
//! format and are not supported here.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};

use crate::error::{Error, Result};
use crate::model::Song;
use crate::songs::parse_song_text;

/// Songs read from an EasyWorship library plus a note for each song that was skipped.
#[derive(Debug, Default)]
pub struct EwImport {
    pub songs: Vec<Song>,
    pub skipped: Vec<String>,
}

fn open_read_only(path: &Path) -> Result<Connection> {
    // `immutable=1` lets us read even while EasyWorship has the file open.
    let uri = format!("file:{}?mode=ro&immutable=1", uri_path(path));
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    Ok(Connection::open_with_flags(uri, flags)?)
}

fn uri_path(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '?' => out.push_str("%3f"),
            '#' => out.push_str("%23"),
            '%' => out.push_str("%25"),
            _ => out.push(c),
        }
    }
    // Windows drive paths need a leading slash in a file: URI (file:/C:/...).
    if out.chars().nth(1) == Some(':') {
        out.insert(0, '/');
    }
    out
}

fn tables(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT name FROM sqlite_master WHERE type = 'table'")?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    Ok(rows.collect::<std::result::Result<_, _>>()?)
}

fn columns(conn: &Connection, table: &str) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info(\"{}\")", table.replace('"', "\"\"")))?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?.into_iter().map(|c| c.to_lowercase()).collect())
}

fn quote(id: &str) -> String {
    format!("\"{}\"", id.replace('"', "\"\""))
}

/// Find the song table: one called `song`/`songs`, or any table with a `title` column.
fn find_song_table(conn: &Connection) -> Result<Option<(String, Vec<String>)>> {
    let mut fallback = None;
    for t in tables(conn)? {
        let cols = columns(conn, &t)?;
        if !cols.iter().any(|c| c == "title") {
            continue;
        }
        if matches!(t.to_lowercase().as_str(), "song" | "songs") {
            return Ok(Some((t, cols)));
        }
        fallback.get_or_insert((t, cols));
    }
    Ok(fallback)
}

/// Find the lyrics table: has a `song_id` column and a `words` (or `lyrics`) column.
fn find_words_table(conn: &Connection) -> Result<Option<(String, String)>> {
    for t in tables(conn)? {
        let cols = columns(conn, &t)?;
        if !cols.iter().any(|c| c == "song_id") {
            continue;
        }
        if let Some(c) = cols.iter().find(|c| *c == "words" || *c == "lyrics") {
            return Ok(Some((t, c.clone())));
        }
    }
    Ok(None)
}

/// `SongWords.db` next to `Songs.db`, matched case-insensitively.
fn sibling_words_db(songs_db: &Path) -> Option<PathBuf> {
    let dir = songs_db.parent()?;
    std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| {
        p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case("songwords.db"))
    })
}

/// Read every song from an EasyWorship `Songs.db` (and its sibling `SongWords.db`).
pub fn read_songs(songs_db: &Path) -> Result<EwImport> {
    let conn = open_read_only(songs_db)?;
    let (song_table, cols) = find_song_table(&conn)?.ok_or_else(|| {
        Error::invalid("File ini bukan database lagu EasyWorship (tabel lagu tidak ditemukan). Pilih file Songs.db.")
    })?;

    // Lyrics may live in the same file or in SongWords.db.
    let words_conn = match find_words_table(&conn)? {
        Some(_) => None,
        None => {
            let p = sibling_words_db(songs_db).ok_or_else(|| {
                Error::invalid("File SongWords.db tidak ada di folder yang sama dengan Songs.db. Salin keduanya ke satu folder.")
            })?;
            Some(open_read_only(&p)?)
        }
    };
    let wconn = words_conn.as_ref().unwrap_or(&conn);
    let (words_table, words_col) = find_words_table(wconn)?
        .ok_or_else(|| Error::invalid("Tabel lirik tidak ditemukan di SongWords.db"))?;

    let pick = |names: &[&str]| names.iter().find(|n| cols.iter().any(|c| c == *n)).map(|n| n.to_string());
    let id_col = pick(&["rowid", "id", "song_id"]).unwrap_or_else(|| "rowid".into());
    let col_or_empty = |names: &[&str]| pick(names).map(|c| quote(&c)).unwrap_or_else(|| "''".into());
    let sql = format!(
        "SELECT {id}, {title}, {author}, {copyright}, {ccli} FROM {table}",
        id = if id_col == "rowid" { "rowid".to_string() } else { quote(&id_col) },
        title = quote("title"),
        author = col_or_empty(&["author", "authors"]),
        copyright = col_or_empty(&["copyright"]),
        ccli = col_or_empty(&["ccli", "ccli_number", "ccli_no"]),
        table = quote(&song_table),
    );

    let mut words_stmt = wconn.prepare(&format!(
        "SELECT {} FROM {} WHERE song_id = ?1 ORDER BY rowid",
        quote(&words_col),
        quote(&words_table)
    ))?;

    let mut out = EwImport::default();
    let mut stmt = conn.prepare(&sql)?;
    let mut rows = stmt.query([])?;
    while let Some(r) = rows.next()? {
        let id: i64 = r.get(0)?;
        let text_of = |i: usize| -> String {
            r.get_ref(i).ok().and_then(|v| v.as_str().ok().map(str::to_string)).unwrap_or_default()
        };
        let title = text_of(1).trim().to_string();
        let words: Vec<String> = words_stmt
            .query_map([id], |w| w.get::<_, Option<String>>(0))?
            .filter_map(|w| w.ok().flatten())
            .collect();
        let text = words.iter().map(|w| ew_lyrics_to_editor_text(&rtf_to_text(w))).collect::<Vec<_>>().join("\n\n");
        let parsed = parse_song_text(&text);
        if parsed.sections.is_empty() {
            out.skipped.push(format!("{}: liriknya kosong", if title.is_empty() { "(tanpa judul)" } else { &title }));
            continue;
        }
        out.songs.push(Song {
            id: None,
            title: if title.is_empty() { "Tanpa judul".into() } else { title },
            author: text_of(2).trim().to_string(),
            copyright: text_of(3).trim().to_string(),
            ccli: text_of(4).trim().to_string(),
            verse_order: parsed.order.join(" "),
            sections: parsed.sections,
        });
    }
    Ok(out)
}

/// A line that is only a section name (e.g. `Verse 1`, `Chorus`, `Reff:`) becomes a `[header]`.
pub fn ew_lyrics_to_editor_text(text: &str) -> String {
    text.lines()
        .map(|line| {
            let t = line.trim().trim_end_matches(':').trim();
            let word: String = t.chars().filter(|c| c.is_alphabetic() || *c == '-' || *c == ' ').collect();
            let word = word.trim().to_lowercase().replace(['-', ' '], "");
            let digits_ok = t.chars().filter(|c| c.is_ascii_digit()).count() <= 2;
            let known = matches!(
                word.as_str(),
                "verse" | "chorus" | "bridge" | "prechorus" | "tag" | "ending" | "intro" | "outro" | "refrain"
                    | "reff" | "ref" | "bait" | "coda" | "prareff" | "penutup"
            );
            if known && digits_ok && t.len() <= 20 {
                format!("[{t}]")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// ------------------------------------------------------------------ RTF

const CP1252_HIGH: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

fn cp1252(b: u8) -> char {
    if (0x80..0xa0).contains(&b) {
        CP1252_HIGH[(b - 0x80) as usize]
    } else {
        b as char
    }
}

const SKIP_DESTINATIONS: &[&str] = &[
    "fonttbl", "colortbl", "stylesheet", "info", "pict", "header", "footer", "headerl", "headerr",
    "footerl", "footerr", "listtable", "listoverridetable", "rsidtbl", "generator", "xmlnstbl",
    "themedata", "colorschememapping", "latentstyles", "datastore", "mmathpr", "object", "fldinst",
    "filetbl", "revtbl", "pgdsctbl",
];

#[derive(Clone, Copy)]
struct Group {
    skip: bool,
    uc: usize,
}

/// Convert RTF to plain text. Paragraphs become lines; formatting is dropped.
/// Input that is not RTF is returned unchanged.
pub fn rtf_to_text(rtf: &str) -> String {
    let trimmed = rtf.trim_start();
    if !trimmed.starts_with("{\\rtf") {
        return rtf.replace("\r\n", "\n");
    }
    let chars: Vec<char> = trimmed.chars().collect();
    let mut out = String::new();
    let mut stack: Vec<Group> = Vec::new();
    let mut cur = Group { skip: false, uc: 1 };
    let mut skip_chars = 0usize; // fallback characters after \uN
    let mut group_start = false;
    let mut i = 0;

    let emit = |out: &mut String, cur: &Group, skip_chars: &mut usize, c: char| {
        if *skip_chars > 0 {
            *skip_chars -= 1;
        } else if !cur.skip {
            out.push(c);
        }
    };

    while i < chars.len() {
        let c = chars[i];
        match c {
            '{' => {
                stack.push(cur);
                group_start = true;
                i += 1;
                continue;
            }
            '}' => {
                cur = stack.pop().unwrap_or(Group { skip: false, uc: 1 });
                i += 1;
            }
            '\\' => {
                let next = chars.get(i + 1).copied().unwrap_or(' ');
                if next.is_ascii_alphabetic() {
                    let mut j = i + 1;
                    while j < chars.len() && chars[j].is_ascii_alphabetic() {
                        j += 1;
                    }
                    let word: String = chars[i + 1..j].iter().collect();
                    let num_start = j;
                    if j < chars.len() && chars[j] == '-' {
                        j += 1;
                    }
                    while j < chars.len() && chars[j].is_ascii_digit() {
                        j += 1;
                    }
                    let param: Option<i64> = if j > num_start { chars[num_start..j].iter().collect::<String>().parse().ok() } else { None };
                    if j < chars.len() && chars[j] == ' ' {
                        j += 1;
                    }
                    i = j;
                    if group_start && SKIP_DESTINATIONS.contains(&word.to_ascii_lowercase().as_str()) {
                        cur.skip = true;
                    }
                    match word.as_str() {
                        "par" | "line" | "sect" | "page" => emit(&mut out, &cur, &mut 0, '\n'),
                        "tab" => emit(&mut out, &cur, &mut 0, ' '),
                        "emdash" => emit(&mut out, &cur, &mut skip_chars, '—'),
                        "endash" => emit(&mut out, &cur, &mut skip_chars, '–'),
                        "bullet" => emit(&mut out, &cur, &mut skip_chars, '•'),
                        "lquote" => emit(&mut out, &cur, &mut skip_chars, '‘'),
                        "rquote" => emit(&mut out, &cur, &mut skip_chars, '’'),
                        "ldblquote" => emit(&mut out, &cur, &mut skip_chars, '“'),
                        "rdblquote" => emit(&mut out, &cur, &mut skip_chars, '”'),
                        "uc" => cur.uc = param.unwrap_or(1).clamp(0, 10) as usize,
                        "u" => {
                            if let Some(mut n) = param {
                                if n < 0 {
                                    n += 65536;
                                }
                                if let Some(ch) = char::from_u32(n as u32) {
                                    emit(&mut out, &cur, &mut 0, ch);
                                }
                                skip_chars = cur.uc;
                            }
                        }
                        _ => {}
                    }
                } else {
                    i += 2;
                    match next {
                        '\\' | '{' | '}' => emit(&mut out, &cur, &mut skip_chars, next),
                        '~' => emit(&mut out, &cur, &mut skip_chars, ' '),
                        '_' => emit(&mut out, &cur, &mut skip_chars, '-'),
                        '*' => cur.skip = true,
                        '\n' | '\r' => emit(&mut out, &cur, &mut 0, '\n'),
                        '\'' => {
                            let hex: String = chars.iter().skip(i).take(2).collect();
                            i += hex.len();
                            if let Ok(b) = u8::from_str_radix(&hex, 16) {
                                emit(&mut out, &cur, &mut skip_chars, cp1252(b));
                            }
                        }
                        _ => {}
                    }
                }
            }
            '\r' | '\n' => i += 1,
            _ => {
                emit(&mut out, &cur, &mut skip_chars, c);
                i += 1;
            }
        }
        group_start = false;
    }

    // Tidy: trim line ends, at most one blank line in a row, no leading/trailing blanks.
    let mut lines: Vec<&str> = Vec::new();
    for l in out.lines().map(str::trim_end) {
        if l.trim().is_empty() && lines.last().is_none_or(|p| p.is_empty()) {
            continue;
        }
        lines.push(if l.trim().is_empty() { "" } else { l });
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}
