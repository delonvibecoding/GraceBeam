//! First-run content: public-domain sample songs and a small KJV sample.

use gracebeam_core::{bible, openlyrics, Db, Result};

const SEEDED_KEY: &str = "seeded_v1";

const AMAZING_GRACE: &str = include_str!("../../samples/songs/amazing-grace.xml");
const BLESSED_ASSURANCE: &str = include_str!("../../samples/songs/blessed-assurance.txt");
const HOLY_HOLY_HOLY: &str = include_str!("../../samples/songs/holy-holy-holy.txt");
const KJV_SAMPLE: &str = include_str!("../../samples/bible/kjv-sample.osis.xml");

pub fn seed_if_empty(db: &Db) -> Result<()> {
    if db.get_setting(SEEDED_KEY)?.is_some() {
        return Ok(());
    }
    if db.song_count()? == 0 {
        db.save_song(&openlyrics::parse(AMAZING_GRACE)?)?;
        db.save_song(&openlyrics::parse_plain_text("Blessed Assurance", BLESSED_ASSURANCE)?)?;
        db.save_song(&openlyrics::parse_plain_text("Holy, Holy, Holy", HOLY_HOLY_HOLY)?)?;
    }
    if db.list_bibles()?.is_empty() {
        db.import_bible(&bible::parse_module(KJV_SAMPLE, "KJV")?)?;
    }
    db.set_setting(SEEDED_KEY, "1")
}
