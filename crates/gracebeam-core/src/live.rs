//! Live output state. The backend owns it; every change produces a [`LiveFrame`]
//! that is broadcast to the operator and output windows.

use serde::{Deserialize, Serialize};

use crate::model::{Media, Presentation};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Show the current slide.
    #[default]
    Normal,
    /// Everything black.
    Black,
    /// Hide text, keep the background.
    Clear,
    /// Show the logo.
    Logo,
}

/// Everything the output window needs to draw the current state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct LiveFrame {
    /// Increases with every change, so stale events can be ignored.
    pub seq: u64,
    pub title: String,
    pub label: String,
    pub text: String,
    pub footer: String,
    pub media: Option<Media>,
    pub mode: Mode,
    /// Index of the current slide, `None` when nothing is live.
    pub index: Option<usize>,
    pub count: usize,
}

#[derive(Debug, Default)]
pub struct LiveState {
    presentation: Option<Presentation>,
    index: usize,
    mode: Mode,
    seq: u64,
}

impl LiveState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn presentation(&self) -> Option<&Presentation> {
        self.presentation.as_ref()
    }

    pub fn frame(&self) -> LiveFrame {
        let mut f = LiveFrame { seq: self.seq, mode: self.mode, ..LiveFrame::default() };
        if let Some(p) = &self.presentation {
            f.title = p.title.clone();
            f.count = p.slides.len();
            if let Some(s) = p.slides.get(self.index) {
                f.index = Some(self.index);
                f.label = s.label.clone();
                f.text = s.text.clone();
                f.footer = s.footer.clone();
                f.media = s.media.clone();
            }
        }
        f
    }

    fn bump(&mut self) -> LiveFrame {
        self.seq += 1;
        self.frame()
    }

    /// Put a presentation on screen at `index` (clamped). The display mode is kept,
    /// so a black screen stays black until the operator lifts it.
    pub fn go_live(&mut self, p: Presentation, index: usize) -> LiveFrame {
        self.index = index.min(p.slides.len().saturating_sub(1));
        self.presentation = Some(p);
        self.bump()
    }

    /// Jump to a slide. Out-of-range indexes are ignored (returns `None`).
    pub fn goto(&mut self, index: usize) -> Option<LiveFrame> {
        let len = self.presentation.as_ref()?.slides.len();
        if index >= len || index == self.index {
            return None;
        }
        self.index = index;
        Some(self.bump())
    }

    pub fn next_slide(&mut self) -> Option<LiveFrame> {
        self.goto(self.index + 1)
    }

    pub fn prev_slide(&mut self) -> Option<LiveFrame> {
        self.goto(self.index.checked_sub(1)?)
    }

    /// Toggle a mode: pressing Black while black returns to Normal.
    pub fn toggle(&mut self, mode: Mode) -> LiveFrame {
        self.mode = if self.mode == mode { Mode::Normal } else { mode };
        self.bump()
    }

    pub fn set_mode(&mut self, mode: Mode) -> LiveFrame {
        self.mode = mode;
        self.bump()
    }

    /// Remove the live item entirely (the output shows only the theme background).
    pub fn unload(&mut self) -> LiveFrame {
        self.presentation = None;
        self.index = 0;
        self.bump()
    }

    /// Re-broadcast after something that affects rendering changed (e.g. the theme).
    pub fn touch(&mut self) -> LiveFrame {
        self.bump()
    }
}
