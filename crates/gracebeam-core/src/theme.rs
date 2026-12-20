//! Output theme: typography, layout, background and transitions.

use serde::{Deserialize, Serialize};

use crate::db::Db;
use crate::error::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum HAlign {
    Left,
    #[default]
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum VAlign {
    Top,
    #[default]
    Middle,
    Bottom,
}

/// All sizes are in pixels of a 1920×1080 canvas; the renderer scales them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Theme {
    pub font_family: String,
    pub font_size: u32,
    pub font_weight: u32,
    pub line_height: f32,
    pub color: String,
    pub uppercase: bool,
    pub shadow: bool,
    pub shadow_blur: u32,
    pub outline: u32,
    pub outline_color: String,
    pub align: HAlign,
    pub valign: VAlign,
    pub padding: u32,
    pub show_footer: bool,
    pub footer_size: u32,
    pub bg_color: String,
    pub bg_image: String,
    pub bg_video: String,
    /// 0..=90: darkness of the overlay over image/video backgrounds.
    pub bg_dim: u32,
    pub logo_path: String,
    pub transition_ms: u32,
    /// Max lines per song slide (0 = no limit).
    pub max_lines: u32,
}

impl Default for Theme {
    fn default() -> Self {
        Theme {
            font_family: "\"Atkinson Hyperlegible Next\", \"Segoe UI\", \"Noto Sans\", Arial, sans-serif".into(),
            font_size: 88,
            font_weight: 700,
            line_height: 1.25,
            color: "#ffffff".into(),
            uppercase: false,
            shadow: true,
            shadow_blur: 12,
            outline: 0,
            outline_color: "#000000".into(),
            align: HAlign::Center,
            valign: VAlign::Middle,
            padding: 96,
            show_footer: true,
            footer_size: 30,
            bg_color: "#0b1020".into(),
            bg_image: String::new(),
            bg_video: String::new(),
            bg_dim: 35,
            logo_path: String::new(),
            transition_ms: 300,
            max_lines: 4,
        }
    }
}

fn valid_color(c: &str) -> bool {
    let h = c.strip_prefix('#').unwrap_or("");
    matches!(h.len(), 3 | 4 | 6 | 8) && h.chars().all(|c| c.is_ascii_hexdigit())
}

impl Theme {
    /// Clamp values to safe ranges and reset invalid colors, so a bad saved theme can't break output.
    pub fn sanitized(mut self) -> Theme {
        let d = Theme::default();
        self.font_size = self.font_size.clamp(16, 400);
        self.font_weight = (self.font_weight / 100 * 100).clamp(100, 900);
        if !self.line_height.is_finite() {
            self.line_height = d.line_height;
        }
        self.line_height = self.line_height.clamp(0.8, 3.0);
        self.shadow_blur = self.shadow_blur.min(80);
        self.outline = self.outline.min(20);
        self.padding = self.padding.min(400);
        self.footer_size = self.footer_size.clamp(10, 120);
        self.bg_dim = self.bg_dim.min(90);
        self.transition_ms = self.transition_ms.min(5000);
        self.max_lines = self.max_lines.min(20);
        for (c, def) in [
            (&mut self.color, &d.color),
            (&mut self.outline_color, &d.outline_color),
            (&mut self.bg_color, &d.bg_color),
        ] {
            if !valid_color(c) {
                *c = def.clone();
            }
        }
        // Font family goes into CSS; strip characters that could end the declaration.
        self.font_family.retain(|c| !matches!(c, ';' | '{' | '}' | '<' | '>' | '\\'));
        if self.font_family.trim().is_empty() {
            self.font_family = d.font_family;
        }
        self
    }
}

const THEME_KEY: &str = "theme";

impl Db {
    pub fn load_theme(&self) -> Result<Theme> {
        Ok(match self.get_setting(THEME_KEY)? {
            Some(json) => serde_json::from_str::<Theme>(&json).unwrap_or_default().sanitized(),
            None => Theme::default(),
        })
    }

    pub fn save_theme(&self, theme: &Theme) -> Result<Theme> {
        let t = theme.clone().sanitized();
        self.set_setting(THEME_KEY, &serde_json::to_string(&t)?)?;
        Ok(t)
    }
}
