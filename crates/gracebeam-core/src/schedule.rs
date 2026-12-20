//! Service schedule (order of worship) and conversion of items to slides.

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::db::Db;
use crate::error::{Error, Result};
use crate::model::{Media, Presentation, Slide};
use crate::songs;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ScheduleItem {
    Song { song_id: i64, title: String },
    Bible { bible_id: i64, reference: String, title: String },
    Text { title: String, text: String },
    Media { title: String, path: String },
}

impl ScheduleItem {
    pub fn title(&self) -> &str {
        match self {
            ScheduleItem::Song { title, .. }
            | ScheduleItem::Bible { title, .. }
            | ScheduleItem::Text { title, .. }
            | ScheduleItem::Media { title, .. } => title,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Schedule {
    pub id: Option<i64>,
    pub name: String,
    pub items: Vec<ScheduleItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleSummary {
    pub id: i64,
    pub name: String,
    pub item_count: usize,
    pub updated_at: i64,
}

impl Db {
    pub fn save_schedule(&self, s: &Schedule) -> Result<i64> {
        let name = s.name.trim();
        let name = if name.is_empty() { "Ibadah" } else { name };
        let items = serde_json::to_string(&s.items)?;
        match s.id {
            Some(id) => {
                let n = self.conn.execute(
                    "UPDATE schedules SET name = ?1, items = ?2, updated_at = unixepoch() WHERE id = ?3",
                    params![name, items, id],
                )?;
                if n == 0 {
                    return Err(Error::NotFound(format!("Jadwal #{id}")));
                }
                Ok(id)
            }
            None => {
                self.conn
                    .execute("INSERT INTO schedules(name, items) VALUES (?1, ?2)", params![name, items])?;
                Ok(self.conn.last_insert_rowid())
            }
        }
    }

    pub fn load_schedule(&self, id: i64) -> Result<Schedule> {
        let (name, items): (String, String) = self
            .conn
            .query_row("SELECT name, items FROM schedules WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("Jadwal #{id}")))?;
        Ok(Schedule { id: Some(id), name, items: serde_json::from_str(&items)? })
    }

    pub fn list_schedules(&self) -> Result<Vec<ScheduleSummary>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, items, updated_at FROM schedules ORDER BY updated_at DESC, id DESC")?;
        let rows = stmt.query_map([], |r| {
            let items: String = r.get(2)?;
            let count = serde_json::from_str::<Vec<serde_json::Value>>(&items).map(|v| v.len()).unwrap_or(0);
            Ok(ScheduleSummary { id: r.get(0)?, name: r.get(1)?, item_count: count, updated_at: r.get(3)? })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    pub fn delete_schedule(&self, id: i64) -> Result<()> {
        let n = self.conn.execute("DELETE FROM schedules WHERE id = ?1", [id])?;
        if n == 0 {
            return Err(Error::NotFound(format!("Jadwal #{id}")));
        }
        Ok(())
    }

    /// How much each song is used in saved schedules, weighted by recency: every use counts
    /// 1.0, halving for each 45 days since the schedule was last saved.
    pub fn song_usage(&self) -> Result<std::collections::HashMap<i64, f64>> {
        let now: i64 = self.conn.query_row("SELECT unixepoch()", [], |r| r.get(0))?;
        let mut stmt = self.conn.prepare_cached("SELECT items, updated_at FROM schedules")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        let mut usage = std::collections::HashMap::new();
        for row in rows {
            let (items, at) = row?;
            let Ok(items) = serde_json::from_str::<Vec<ScheduleItem>>(&items) else { continue };
            let age_days = (now - at).max(0) as f64 / 86_400.0;
            let w = 0.5f64.powf(age_days / 45.0);
            for it in items {
                if let ScheduleItem::Song { song_id, .. } = it {
                    *usage.entry(song_id).or_insert(0.0) += w;
                }
            }
        }
        Ok(usage)
    }

    /// Build the slides for a schedule item using the current song line limit.
    pub fn presentation_for(&self, item: &ScheduleItem, max_lines: usize) -> Result<Presentation> {
        match item {
            ScheduleItem::Song { song_id, .. } => {
                Ok(songs::song_presentation(&self.get_song(*song_id)?, max_lines))
            }
            ScheduleItem::Bible { bible_id, reference, .. } => self.bible_presentation(*bible_id, reference),
            ScheduleItem::Text { title, text } => {
                let p = songs::text_presentation(title, text, max_lines);
                if p.slides.is_empty() {
                    return Err(Error::invalid("Teks masih kosong"));
                }
                Ok(p)
            }
            ScheduleItem::Media { title, path } => {
                let media = Media::from_path(path)
                    .ok_or_else(|| Error::invalid(format!("Format media tidak didukung: {path}")))?;
                Ok(Presentation {
                    title: title.clone(),
                    slides: vec![Slide { label: title.clone(), media: Some(media), ..Slide::default() }],
                })
            }
        }
    }
}
