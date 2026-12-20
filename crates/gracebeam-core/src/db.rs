//! SQLite storage: schema, migrations, settings and the song library.

use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{Error, Result};
use crate::model::{Section, Song, SongSummary};
use crate::{fuzzy, songs};

const SCHEMA_V1: &str = r#"
CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE songs (
    id          INTEGER PRIMARY KEY,
    title       TEXT NOT NULL,
    author      TEXT NOT NULL DEFAULT '',
    copyright   TEXT NOT NULL DEFAULT '',
    ccli        TEXT NOT NULL DEFAULT '',
    verse_order TEXT NOT NULL DEFAULT '',
    updated_at  INTEGER NOT NULL DEFAULT (unixepoch())
);

CREATE TABLE song_sections (
    id       INTEGER PRIMARY KEY,
    song_id  INTEGER NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    name     TEXT NOT NULL,
    label    TEXT NOT NULL,
    text     TEXT NOT NULL
);
CREATE INDEX song_sections_song ON song_sections(song_id, position);

-- rowid = songs.id, maintained by the application.
CREATE VIRTUAL TABLE songs_fts USING fts5(
    title, author, lyrics,
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TABLE bibles (
    id        INTEGER PRIMARY KEY,
    abbrev    TEXT NOT NULL UNIQUE,
    name      TEXT NOT NULL,
    language  TEXT NOT NULL DEFAULT '',
    copyright TEXT NOT NULL DEFAULT ''
);

CREATE TABLE verses (
    id       INTEGER PRIMARY KEY,
    bible_id INTEGER NOT NULL REFERENCES bibles(id) ON DELETE CASCADE,
    book     INTEGER NOT NULL,
    chapter  INTEGER NOT NULL,
    verse    INTEGER NOT NULL,
    text     TEXT NOT NULL,
    UNIQUE (bible_id, book, chapter, verse)
);

CREATE VIRTUAL TABLE verses_fts USING fts5(
    text,
    content = 'verses', content_rowid = 'id',
    tokenize = 'unicode61 remove_diacritics 2'
);
CREATE TRIGGER verses_ai AFTER INSERT ON verses BEGIN
    INSERT INTO verses_fts(rowid, text) VALUES (new.id, new.text);
END;
CREATE TRIGGER verses_ad AFTER DELETE ON verses BEGIN
    INSERT INTO verses_fts(verses_fts, rowid, text) VALUES ('delete', old.id, old.text);
END;

CREATE TABLE schedules (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL,
    items      TEXT NOT NULL,
    updated_at INTEGER NOT NULL DEFAULT (unixepoch())
);
"#;

const MIGRATIONS: &[&str] = &[SCHEMA_V1];

pub struct Db {
    pub(crate) conn: Connection,
}

impl Db {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        let _mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
        conn.execute_batch("PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;")?;
        let db = Db { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<()> {
        let version: usize = self
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?
            .try_into()
            .unwrap_or(0);
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version) {
            let tx = self.conn.unchecked_transaction()?;
            tx.execute_batch(sql)?;
            tx.execute_batch(&format!("PRAGMA user_version = {}", i + 1))?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn schema_version(&self) -> Result<i64> {
        Ok(self.conn.query_row("PRAGMA user_version", [], |r| r.get(0))?)
    }

    // ---------------------------------------------------------------- settings

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0))
            .optional()?)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    // ---------------------------------------------------------------- songs

    /// Insert (id = None) or update a song. Returns its id.
    pub fn save_song(&self, song: &Song) -> Result<i64> {
        validate_song(song)?;
        let tx = self.conn.unchecked_transaction()?;
        let id = write_song(&tx, song)?;
        tx.commit()?;
        Ok(id)
    }

    /// Insert many songs in one transaction (fast for big imports). Invalid songs are skipped
    /// and reported; the rest are kept. Returns (saved count, error messages).
    pub fn save_songs(&self, songs: &[Song]) -> Result<(usize, Vec<String>)> {
        let mut tx = self.conn.unchecked_transaction()?;
        let mut saved = 0;
        let mut errors = Vec::new();
        for song in songs {
            if song.id.is_none() && is_duplicate(&tx, song)? {
                errors.push(format!("{}: sudah ada, dilewati", song.title.trim()));
                continue;
            }
            let result = validate_song(song).and_then(|_| {
                let sp = tx.savepoint()?;
                write_song(&sp, song)?;
                sp.commit()?;
                Ok(())
            });
            match result {
                Ok(()) => saved += 1,
                Err(e) => {
                    let name = if song.title.trim().is_empty() { "(tanpa judul)" } else { song.title.trim() };
                    errors.push(format!("{name}: {e}"));
                }
            }
        }
        tx.commit()?;
        Ok((saved, errors))
    }

    pub fn get_song(&self, id: i64) -> Result<Song> {
        let mut song = self
            .conn
            .query_row(
                "SELECT id, title, author, copyright, ccli, verse_order FROM songs WHERE id = ?1",
                [id],
                |r| {
                    Ok(Song {
                        id: Some(r.get(0)?),
                        title: r.get(1)?,
                        author: r.get(2)?,
                        copyright: r.get(3)?,
                        ccli: r.get(4)?,
                        verse_order: r.get(5)?,
                        sections: Vec::new(),
                    })
                },
            )
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("Lagu #{id}")))?;
        let mut stmt = self.conn.prepare(
            "SELECT name, label, text FROM song_sections WHERE song_id = ?1 ORDER BY position",
        )?;
        song.sections = stmt
            .query_map([id], |r| {
                Ok(Section { name: r.get(0)?, label: r.get(1)?, text: r.get(2)? })
            })?
            .collect::<std::result::Result<_, _>>()?;
        Ok(song)
    }

    pub fn delete_song(&self, id: i64) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM song_sections WHERE song_id = ?1", [id])?;
        tx.execute("DELETE FROM songs_fts WHERE rowid = ?1", [id])?;
        let n = tx.execute("DELETE FROM songs WHERE id = ?1", [id])?;
        tx.commit()?;
        if n == 0 {
            return Err(Error::NotFound(format!("Lagu #{id}")));
        }
        Ok(())
    }

    pub fn song_count(&self) -> Result<i64> {
        Ok(self.conn.query_row("SELECT COUNT(*) FROM songs", [], |r| r.get(0))?)
    }

    /// Search songs. Full-text search (title weighted highest) runs first; when it finds
    /// few songs, a typo-tolerant pass over titles and first lines fills in, so
    /// "amazng grce" still finds "Amazing Grace". An empty query lists songs that were used
    /// most often and most recently in saved schedules first, then the rest by title.
    pub fn search_songs(&self, query: &str, limit: usize) -> Result<Vec<SongSummary>> {
        let limit = limit.clamp(1, 5000);
        let Some(q) = fts_query(query) else {
            let usage = self.song_usage()?;
            let mut all = self.all_song_summaries()?;
            all.sort_by(|a, b| {
                let (ua, ub) = (usage.get(&a.id).copied().unwrap_or(0.0), usage.get(&b.id).copied().unwrap_or(0.0));
                ub.total_cmp(&ua).then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            });
            all.truncate(limit);
            return Ok(all);
        };
        let mut stmt = self.conn.prepare_cached(
            "SELECT s.id, s.title, s.author, f.lyrics
             FROM songs_fts f JOIN songs s ON s.id = f.rowid
             WHERE songs_fts MATCH ?1
             ORDER BY bm25(songs_fts, 10.0, 3.0, 1.0), s.title COLLATE NOCASE
             LIMIT ?2",
        )?;
        let mut found: Vec<SongSummary> = stmt
            .query_map(params![q, limit as i64], |r| {
                let lyrics: Option<String> = r.get(3)?;
                Ok(SongSummary {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    author: r.get(2)?,
                    first_line: songs::first_line(lyrics.as_deref().unwrap_or("")),
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        if found.len() < 8 && found.len() < limit {
            let qn = fuzzy::normalize(query);
            if qn.chars().filter(|c| c.is_alphanumeric()).count() >= 3 {
                let mut scored: Vec<(f32, SongSummary)> = self
                    .all_song_summaries()?
                    .into_iter()
                    .filter(|s| !found.iter().any(|f| f.id == s.id))
                    .map(|s| {
                        let t = fuzzy::score(&qn, &fuzzy::normalize(&s.title));
                        let l = fuzzy::score(&qn, &fuzzy::normalize(&s.first_line)) * 0.9;
                        (t.max(l), s)
                    })
                    .filter(|(sc, _)| *sc >= FUZZY_MIN)
                    .collect();
                scored.sort_by(|a, b| b.0.total_cmp(&a.0));
                found.extend(scored.into_iter().take(limit - found.len()).map(|(_, s)| s));
            }
        }
        Ok(found)
    }

    fn all_song_summaries(&self) -> Result<Vec<SongSummary>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT s.id, s.title, s.author,
                (SELECT text FROM song_sections WHERE song_id = s.id ORDER BY position LIMIT 1)
             FROM songs s",
        )?;
        let rows = stmt.query_map([], |r| {
            let lyrics: Option<String> = r.get(3)?;
            Ok(SongSummary {
                id: r.get(0)?,
                title: r.get(1)?,
                author: r.get(2)?,
                first_line: songs::first_line(lyrics.as_deref().unwrap_or("")),
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }
}

/// Minimum typo-tolerant match score (0..1) for a song to be suggested.
const FUZZY_MIN: f32 = 0.5;

/// Same title (case-insensitive) and the same lyrics as a song already in the library.
fn is_duplicate(conn: &Connection, song: &Song) -> Result<bool> {
    // Compare with case, accents, punctuation and spacing ignored, so a re-import of the same
    // song typed slightly differently is still caught.
    let lyrics = fuzzy::normalize(&song.sections.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("\n"));
    let mut stmt = conn.prepare_cached(
        "SELECT f.lyrics FROM songs s JOIN songs_fts f ON f.rowid = s.id WHERE s.title = ?1 COLLATE NOCASE",
    )?;
    let found = stmt
        .query_map([song.title.trim()], |r| r.get::<_, String>(0))?
        .filter_map(|r| r.ok())
        .any(|l| fuzzy::normalize(&l) == lyrics);
    Ok(found)
}

fn validate_song(song: &Song) -> Result<()> {
    if song.title.trim().is_empty() {
        return Err(Error::invalid("Judul lagu wajib diisi"));
    }
    if song.sections.iter().all(|s| s.text.trim().is_empty()) {
        return Err(Error::invalid("Lirik lagu masih kosong"));
    }
    Ok(())
}

fn write_song(conn: &Connection, song: &Song) -> Result<i64> {
    let title = song.title.trim();
    let id = match song.id {
        Some(id) => {
            let n = conn.execute(
                "UPDATE songs SET title = ?1, author = ?2, copyright = ?3, ccli = ?4,
                 verse_order = ?5, updated_at = unixepoch() WHERE id = ?6",
                params![title, song.author.trim(), song.copyright.trim(), song.ccli.trim(), song.verse_order.trim(), id],
            )?;
            if n == 0 {
                return Err(Error::NotFound(format!("Lagu #{id}")));
            }
            conn.execute("DELETE FROM song_sections WHERE song_id = ?1", [id])?;
            conn.execute("DELETE FROM songs_fts WHERE rowid = ?1", [id])?;
            id
        }
        None => {
            conn.execute(
                "INSERT INTO songs(title, author, copyright, ccli, verse_order) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![title, song.author.trim(), song.copyright.trim(), song.ccli.trim(), song.verse_order.trim()],
            )?;
            conn.last_insert_rowid()
        }
    };
    {
        let mut stmt = conn.prepare_cached(
            "INSERT INTO song_sections(song_id, position, name, label, text) VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for (pos, s) in song.sections.iter().enumerate() {
            stmt.execute(params![id, pos as i64, s.name, s.label, s.text])?;
        }
    }
    let lyrics = song.sections.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("\n");
    conn.execute(
        "INSERT INTO songs_fts(rowid, title, author, lyrics) VALUES (?1, ?2, ?3, ?4)",
        params![id, title, song.author.trim(), lyrics],
    )?;
    Ok(id)
}

/// Turn free text into a safe FTS5 query: every word becomes a quoted prefix term, AND-ed.
/// Returns `None` when there is nothing to search for.
pub fn fts_query(input: &str) -> Option<String> {
    let terms: Vec<String> = input
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .take(16)
        .map(|t| format!("\"{t}\"*"))
        .collect();
    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" "))
    }
}
