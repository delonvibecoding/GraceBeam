use serde::{Deserialize, Serialize};

/// One part of a song (verse, chorus, bridge...).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    /// Short code: `v1`, `c`, `c2`, `p`, `b`, `i`, `e`, `t`, `o`.
    pub name: String,
    /// Display label: `Verse 1`, `Chorus`...
    pub label: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Song {
    pub id: Option<i64>,
    pub title: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub copyright: String,
    #[serde(default)]
    pub ccli: String,
    /// Space separated section codes, e.g. `v1 c v2 c b c`. Empty = stored order.
    #[serde(default)]
    pub verse_order: String,
    #[serde(default)]
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SongSummary {
    pub id: i64,
    pub title: String,
    pub author: String,
    /// First line of lyrics, for the search list.
    pub first_line: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaKind {
    Image,
    Video,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Media {
    pub path: String,
    pub kind: MediaKind,
}

impl Media {
    /// Guess the media kind from a file extension.
    pub fn from_path(path: &str) -> Option<Media> {
        let ext = std::path::Path::new(path)
            .extension()?
            .to_str()?
            .to_ascii_lowercase();
        let kind = match ext.as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "avif" => MediaKind::Image,
            "mp4" | "webm" | "mov" | "m4v" | "ogv" | "mkv" => MediaKind::Video,
            _ => return None,
        };
        Some(Media { path: path.to_string(), kind })
    }
}

/// One screen of content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Slide {
    pub label: String,
    pub text: String,
    #[serde(default)]
    pub footer: String,
    /// Background that overrides the theme for this slide.
    #[serde(default)]
    pub media: Option<Media>,
}

/// A schedule item turned into slides.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Presentation {
    pub title: String,
    pub slides: Vec<Slide>,
}
