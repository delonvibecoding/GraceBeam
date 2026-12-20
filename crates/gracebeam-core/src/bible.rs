//! Bible modules: storage, lookup by reference and full-text search.

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::books;
use crate::db::{fts_query, Db};
use crate::error::{Error, Result};
use crate::model::{Presentation, Slide};
use crate::reference::{self, Passage};

/// Book names on screen are always Indonesian, whatever the module language.
pub const BOOK_LANG: &str = "id";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BibleInfo {
    #[serde(default)]
    pub id: i64,
    pub abbrev: String,
    pub name: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub copyright: String,
    #[serde(default)]
    pub verse_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verse {
    pub book: u8,
    pub chapter: u16,
    pub verse: u16,
    pub text: String,
}

/// A parsed module, ready to import.
#[derive(Debug, Clone, Default)]
pub struct BibleModule {
    pub info: BibleInfo,
    pub verses: Vec<Verse>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerseHit {
    pub reference: String,
    pub text: String,
}

/// Detect OSIS or Zefania by the root element and parse.
pub fn parse_module(xml: &str, fallback_name: &str) -> Result<BibleModule> {
    let head: String = xml.chars().take(4096).collect::<String>().to_ascii_lowercase();
    let mut m = if head.contains("<osis") {
        crate::osis::parse(xml)?
    } else if head.contains("<xmlbible") {
        crate::zefania::parse(xml)?
    } else {
        return Err(Error::invalid("Format Alkitab tidak dikenali. Gunakan OSIS XML atau Zefania XML."));
    };
    if m.verses.is_empty() {
        return Err(Error::invalid("Modul Alkitab tidak berisi ayat"));
    }
    if m.info.name.trim().is_empty() {
        m.info.name = fallback_name.to_string();
    }
    if m.info.abbrev.trim().is_empty() {
        m.info.abbrev = m
            .info
            .name
            .split_whitespace()
            .filter_map(|w| w.chars().next())
            .collect::<String>()
            .to_uppercase();
    }
    Ok(m)
}

impl Db {
    /// Store a module. Fails if the abbreviation already exists.
    pub fn import_bible(&self, m: &BibleModule) -> Result<i64> {
        let abbrev = m.info.abbrev.trim();
        if abbrev.is_empty() {
            return Err(Error::invalid("Singkatan versi Alkitab wajib ada"));
        }
        let exists: Option<i64> = self
            .conn
            .query_row("SELECT id FROM bibles WHERE abbrev = ?1 COLLATE NOCASE", [abbrev], |r| r.get(0))
            .optional()?;
        if exists.is_some() {
            return Err(Error::invalid(format!("Versi \"{abbrev}\" sudah ada. Hapus dulu kalau mau impor ulang.")));
        }
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO bibles(abbrev, name, language, copyright) VALUES (?1, ?2, ?3, ?4)",
            params![abbrev, m.info.name.trim(), m.info.language.trim(), m.info.copyright.trim()],
        )?;
        let id = tx.last_insert_rowid();
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO verses(bible_id, book, chapter, verse, text) VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;
            for v in &m.verses {
                stmt.execute(params![id, v.book, v.chapter, v.verse, v.text])?;
            }
        }
        tx.commit()?;
        Ok(id)
    }

    pub fn list_bibles(&self) -> Result<Vec<BibleInfo>> {
        let mut stmt = self.conn.prepare(
            "SELECT b.id, b.abbrev, b.name, b.language, b.copyright,
                    (SELECT COUNT(*) FROM verses v WHERE v.bible_id = b.id)
             FROM bibles b ORDER BY b.abbrev COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(BibleInfo {
                id: r.get(0)?,
                abbrev: r.get(1)?,
                name: r.get(2)?,
                language: r.get(3)?,
                copyright: r.get(4)?,
                verse_count: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    pub fn bible_info(&self, id: i64) -> Result<BibleInfo> {
        self.list_bibles()?
            .into_iter()
            .find(|b| b.id == id)
            .ok_or_else(|| Error::NotFound(format!("Alkitab #{id}")))
    }

    pub fn delete_bible(&self, id: i64) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM verses WHERE bible_id = ?1", [id])?;
        let n = tx.execute("DELETE FROM bibles WHERE id = ?1", [id])?;
        tx.commit()?;
        if n == 0 {
            return Err(Error::NotFound(format!("Alkitab #{id}")));
        }
        Ok(())
    }

    pub fn passage_verses(&self, bible_id: i64, p: &Passage) -> Result<Vec<Verse>> {
        let ((c1, v1), (c2, v2)) = p.bounds();
        let mut stmt = self.conn.prepare(
            "SELECT book, chapter, verse, text FROM verses
             WHERE bible_id = ?1 AND book = ?2
               AND (chapter > ?3 OR (chapter = ?3 AND verse >= ?4))
               AND (chapter < ?5 OR (chapter = ?5 AND verse <= ?6))
             ORDER BY chapter, verse
             LIMIT 2000",
        )?;
        let rows = stmt.query_map(params![bible_id, p.book, c1, v1, c2, v2], |r| {
            Ok(Verse { book: r.get(0)?, chapter: r.get(1)?, verse: r.get(2)?, text: r.get(3)? })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// Look up a typed reference and turn it into one slide per verse.
    pub fn bible_presentation(&self, bible_id: i64, reference_text: &str) -> Result<Presentation> {
        let info = self.bible_info(bible_id)?;
        let p = reference::parse(reference_text)?;
        let verses = self.passage_verses(bible_id, &p)?;
        if verses.is_empty() {
            return Err(Error::NotFound(format!("{} di versi {}", p.display(BOOK_LANG), info.abbrev)));
        }
        let book = p.book().display(BOOK_LANG);
        let slides = verses
            .iter()
            .map(|v| {
                let r = format!("{book} {}:{}", v.chapter, v.verse);
                Slide { label: r.clone(), text: v.text.clone(), footer: format!("{r} ({})", info.abbrev), media: None }
            })
            .collect();
        Ok(Presentation { title: format!("{} ({})", p.display(BOOK_LANG), info.abbrev), slides })
    }

    pub fn search_bible(&self, bible_id: i64, query: &str, limit: usize) -> Result<Vec<VerseHit>> {
        let Some(q) = fts_query(query) else { return Ok(Vec::new()) };
        self.bible_info(bible_id)?;
        let mut stmt = self.conn.prepare(
            "SELECT v.book, v.chapter, v.verse, v.text
             FROM verses_fts f JOIN verses v ON v.id = f.rowid
             WHERE verses_fts MATCH ?1 AND v.bible_id = ?2
             ORDER BY v.book, v.chapter, v.verse
             LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![q, bible_id, limit.clamp(1, 500) as i64], |r| {
            let book: u8 = r.get(0)?;
            let chapter: u16 = r.get(1)?;
            let verse: u16 = r.get(2)?;
            let name = books::by_number(book).map(|b| b.display(BOOK_LANG)).unwrap_or("?");
            Ok(VerseHit { reference: format!("{name} {chapter}:{verse}"), text: r.get(3)? })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }
}
