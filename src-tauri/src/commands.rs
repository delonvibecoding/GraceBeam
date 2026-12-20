//! IPC commands. Every command returns `Result<_, gracebeam_core::Error>`, which serializes to a
//! plain message string for the frontend.

use std::path::{Path, PathBuf};

use gracebeam_core::bible::{self, BibleInfo, VerseHit};
use gracebeam_core::live::{LiveFrame, LiveState, Mode};
use gracebeam_core::model::{Media, Presentation, Song, SongSummary};
use gracebeam_core::schedule::{Schedule, ScheduleItem, ScheduleSummary};
use gracebeam_core::theme::Theme;
use gracebeam_core::media::{self, MediaFile};
use gracebeam_core::{easyworship, openlyrics, songs, Db, Error};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::AppState;

type CmdResult<T> = Result<T, Error>;

pub const EVT_FRAME: &str = "live-frame";
pub const EVT_THEME: &str = "theme-changed";

fn db<'a>(state: &'a State<'_, AppState>) -> CmdResult<std::sync::MutexGuard<'a, Db>> {
    state.db.lock().map_err(|_| Error::invalid("Database sedang tidak bisa diakses"))
}

fn live<'a>(state: &'a State<'_, AppState>) -> CmdResult<std::sync::MutexGuard<'a, LiveState>> {
    state.live.lock().map_err(|_| Error::invalid("State live sedang tidak bisa diakses"))
}

fn tauri_err(e: impl std::fmt::Display) -> Error {
    Error::invalid(e.to_string())
}

/// Allow the output webviews to load a local image/video through the asset protocol.
/// Only files with a known media extension are allowed.
pub fn allow_media(app: &AppHandle, path: &str) {
    if !path.is_empty() && Media::from_path(path).is_some() {
        let _ = app.asset_protocol_scope().allow_file(path);
    }
}

pub fn allow_theme_media(app: &AppHandle, theme: &Theme) {
    for p in [&theme.bg_image, &theme.bg_video, &theme.logo_path] {
        allow_media(app, p);
    }
}

fn allow_presentation_media(app: &AppHandle, p: &Presentation) {
    for s in &p.slides {
        if let Some(m) = &s.media {
            allow_media(app, &m.path);
        }
    }
}

fn broadcast(app: &AppHandle, frame: &LiveFrame) {
    let _ = app.emit(EVT_FRAME, frame);
}

fn file_stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

fn read_text(p: &Path) -> CmdResult<String> {
    let bytes = std::fs::read(p)?;
    let text = String::from_utf8(bytes)
        .map_err(|_| Error::invalid(format!("{} bukan teks UTF-8", p.display())))?;
    Ok(text.trim_start_matches('\u{feff}').to_string())
}

// ------------------------------------------------------------------- songs

#[tauri::command]
pub fn search_songs(state: State<'_, AppState>, query: String, limit: Option<usize>) -> CmdResult<Vec<SongSummary>> {
    db(&state)?.search_songs(&query, limit.unwrap_or(200))
}

#[tauri::command]
pub fn get_song(state: State<'_, AppState>, id: i64) -> CmdResult<Song> {
    db(&state)?.get_song(id)
}

/// Song as editor text (sections with `[Label]` headers).
#[tauri::command]
pub fn song_text(state: State<'_, AppState>, id: i64) -> CmdResult<String> {
    Ok(songs::song_to_text(&db(&state)?.get_song(id)?))
}

#[derive(serde::Deserialize)]
pub struct SongForm {
    id: Option<i64>,
    title: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    copyright: String,
    #[serde(default)]
    ccli: String,
    #[serde(default)]
    verse_order: String,
    text: String,
}

#[tauri::command]
pub fn save_song(state: State<'_, AppState>, form: SongForm) -> CmdResult<i64> {
    let song = songs::song_from_editor(
        form.id,
        &form.title,
        &form.author,
        &form.copyright,
        &form.ccli,
        &form.verse_order,
        &form.text,
    );
    db(&state)?.save_song(&song)
}

#[tauri::command]
pub fn delete_song(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    db(&state)?.delete_song(id)
}

#[derive(Serialize)]
pub struct ImportReport {
    imported: usize,
    errors: Vec<String>,
}

/// Import songs: OpenLyrics `.xml`, plain `.txt`, or an EasyWorship 6/7 `Songs.db`
/// (its `SongWords.db` must be in the same folder). Everything is saved in one transaction.
#[tauri::command]
pub async fn import_songs(app: AppHandle, state: State<'_, AppState>) -> CmdResult<ImportReport> {
    let Some(files) = app
        .dialog()
        .file()
        .set_title("Pilih file lagu")
        .add_filter("Semua file lagu", &["xml", "txt", "db"])
        .add_filter("OpenLyrics", &["xml"])
        .add_filter("Teks", &["txt"])
        .add_filter("EasyWorship (Songs.db)", &["db"])
        .blocking_pick_files()
    else {
        return Ok(ImportReport { imported: 0, errors: Vec::new() });
    };
    let mut parsed = Vec::new();
    let mut errors = Vec::new();
    for f in files {
        let path: PathBuf = match f.into_path() {
            Ok(p) => p,
            Err(e) => {
                errors.push(e.to_string());
                continue;
            }
        };
        let name = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        match ext.as_str() {
            "db" => match easyworship::read_songs(&path) {
                Ok(r) => {
                    parsed.extend(r.songs);
                    errors.extend(r.skipped);
                }
                Err(e) => errors.push(format!("{name}: {e}")),
            },
            _ => {
                let result = read_text(&path).and_then(|text| {
                    if ext == "xml" {
                        openlyrics::parse(&text)
                    } else {
                        openlyrics::parse_plain_text(&file_stem(&path), &text)
                    }
                });
                match result {
                    Ok(song) => parsed.push(song),
                    Err(e) => errors.push(format!("{name}: {e}")),
                }
            }
        }
    }
    let (imported, save_errors) = db(&state)?.save_songs(&parsed)?;
    errors.extend(save_errors);
    Ok(ImportReport { imported, errors })
}

#[tauri::command]
pub async fn export_song(app: AppHandle, state: State<'_, AppState>, id: i64) -> CmdResult<bool> {
    let song = db(&state)?.get_song(id)?;
    let safe: String = song
        .title
        .chars()
        .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' { c } else { '_' })
        .collect();
    let Some(target) = app
        .dialog()
        .file()
        .set_title("Simpan lagu sebagai file OpenLyrics")
        .set_file_name(format!("{}.xml", safe.trim()))
        .add_filter("OpenLyrics", &["xml"])
        .blocking_save_file()
    else {
        return Ok(false);
    };
    let path = target.into_path().map_err(tauri_err)?;
    std::fs::write(path, openlyrics::export(&song))?;
    Ok(true)
}

// ------------------------------------------------------------------- bible

#[tauri::command]
pub fn list_bibles(state: State<'_, AppState>) -> CmdResult<Vec<BibleInfo>> {
    db(&state)?.list_bibles()
}

#[tauri::command]
pub async fn import_bible(app: AppHandle, state: State<'_, AppState>) -> CmdResult<Option<BibleInfo>> {
    let Some(file) = app
        .dialog()
        .file()
        .set_title("Pilih file Alkitab (OSIS atau Zefania XML)")
        .add_filter("Alkitab XML", &["xml", "osis"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = file.into_path().map_err(tauri_err)?;
    let text = read_text(&path)?;
    let module = bible::parse_module(&text, &file_stem(&path))?;
    let db = db(&state)?;
    let id = db.import_bible(&module)?;
    Ok(Some(db.bible_info(id)?))
}

#[tauri::command]
pub fn delete_bible(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    db(&state)?.delete_bible(id)
}

#[tauri::command]
pub fn bible_lookup(state: State<'_, AppState>, bible_id: i64, reference: String) -> CmdResult<Presentation> {
    db(&state)?.bible_presentation(bible_id, &reference)
}

#[tauri::command]
pub fn bible_search(state: State<'_, AppState>, bible_id: i64, query: String) -> CmdResult<Vec<VerseHit>> {
    db(&state)?.search_bible(bible_id, &query, 100)
}

// ------------------------------------------------------------------- schedule

#[tauri::command]
pub fn list_schedules(state: State<'_, AppState>) -> CmdResult<Vec<ScheduleSummary>> {
    db(&state)?.list_schedules()
}

#[tauri::command]
pub fn save_schedule(state: State<'_, AppState>, schedule: Schedule) -> CmdResult<i64> {
    db(&state)?.save_schedule(&schedule)
}

#[tauri::command]
pub fn load_schedule(state: State<'_, AppState>, id: i64) -> CmdResult<Schedule> {
    db(&state)?.load_schedule(id)
}

#[tauri::command]
pub fn delete_schedule(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    db(&state)?.delete_schedule(id)
}

#[tauri::command]
pub fn presentation_for(app: AppHandle, state: State<'_, AppState>, item: ScheduleItem) -> CmdResult<Presentation> {
    let db = db(&state)?;
    let max_lines = db.load_theme()?.max_lines as usize;
    let p = db.presentation_for(&item, max_lines)?;
    allow_presentation_media(&app, &p);
    Ok(p)
}

// ------------------------------------------------------------------- live

#[tauri::command]
pub fn live_go(app: AppHandle, state: State<'_, AppState>, presentation: Presentation, index: usize) -> CmdResult<LiveFrame> {
    allow_presentation_media(&app, &presentation);
    let f = live(&state)?.go_live(presentation, index);
    broadcast(&app, &f);
    Ok(f)
}

fn nav(app: &AppHandle, state: &State<'_, AppState>, f: impl FnOnce(&mut LiveState) -> Option<LiveFrame>) -> CmdResult<LiveFrame> {
    let mut l = live(state)?;
    match f(&mut l) {
        Some(frame) => {
            broadcast(app, &frame);
            Ok(frame)
        }
        None => Ok(l.frame()),
    }
}

#[tauri::command]
pub fn live_next(app: AppHandle, state: State<'_, AppState>) -> CmdResult<LiveFrame> {
    nav(&app, &state, |l| l.next_slide())
}

#[tauri::command]
pub fn live_prev(app: AppHandle, state: State<'_, AppState>) -> CmdResult<LiveFrame> {
    nav(&app, &state, |l| l.prev_slide())
}

#[tauri::command]
pub fn live_goto(app: AppHandle, state: State<'_, AppState>, index: usize) -> CmdResult<LiveFrame> {
    nav(&app, &state, |l| l.goto(index))
}

#[tauri::command]
pub fn live_toggle(app: AppHandle, state: State<'_, AppState>, mode: Mode) -> CmdResult<LiveFrame> {
    nav(&app, &state, |l| Some(l.toggle(mode)))
}

#[tauri::command]
pub fn live_set_mode(app: AppHandle, state: State<'_, AppState>, mode: Mode) -> CmdResult<LiveFrame> {
    nav(&app, &state, |l| Some(l.set_mode(mode)))
}

#[tauri::command]
pub fn live_unload(app: AppHandle, state: State<'_, AppState>) -> CmdResult<LiveFrame> {
    nav(&app, &state, |l| Some(l.unload()))
}

#[tauri::command]
pub fn live_frame(state: State<'_, AppState>) -> CmdResult<LiveFrame> {
    Ok(live(&state)?.frame())
}

// ------------------------------------------------------------------- theme & media

#[tauri::command]
pub fn get_theme(state: State<'_, AppState>) -> CmdResult<Theme> {
    db(&state)?.load_theme()
}

#[tauri::command]
pub fn set_theme(app: AppHandle, state: State<'_, AppState>, theme: Theme) -> CmdResult<Theme> {
    let saved = db(&state)?.save_theme(&theme)?;
    allow_theme_media(&app, &saved);
    let _ = app.emit(EVT_THEME, &saved);
    Ok(saved)
}

/// Pick an image or video file. `kind` is "image", "video" or "any".
#[tauri::command]
pub async fn pick_media(app: AppHandle, kind: String) -> CmdResult<Option<String>> {
    const IMAGES: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "avif"];
    const VIDEOS: &[&str] = &["mp4", "webm", "mov", "m4v", "ogv", "mkv"];
    let mut dlg = app.dialog().file().set_title("Pilih gambar atau video");
    if kind != "video" {
        dlg = dlg.add_filter("Gambar", IMAGES);
    }
    if kind != "image" {
        dlg = dlg.add_filter("Video", VIDEOS);
    }
    let Some(file) = dlg.blocking_pick_file() else { return Ok(None) };
    let path = file.into_path().map_err(tauri_err)?.to_string_lossy().into_owned();
    if Media::from_path(&path).is_none() {
        return Err(Error::invalid("Format file tidak didukung"));
    }
    allow_media(&app, &path);
    Ok(Some(path))
}

// ------------------------------------------------------------------- media library

const MEDIA_FOLDERS_KEY: &str = "media_folders";
const MEDIA_LIMIT: usize = 3000;

pub fn media_folders(db: &Db) -> Vec<String> {
    db.get_setting(MEDIA_FOLDERS_KEY)
        .ok()
        .flatten()
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default()
}

pub fn allow_media_folders(app: &AppHandle, folders: &[String]) {
    for f in folders {
        let _ = app.asset_protocol_scope().allow_directory(f, true);
    }
}

#[derive(Serialize)]
pub struct MediaLibrary {
    folders: Vec<String>,
    files: Vec<MediaFile>,
    truncated: bool,
}

fn library(app: &AppHandle, folders: Vec<String>) -> MediaLibrary {
    allow_media_folders(app, &folders);
    let files = media::scan(&folders, MEDIA_LIMIT);
    MediaLibrary { truncated: files.len() >= MEDIA_LIMIT, folders, files }
}

#[tauri::command]
pub async fn list_media(app: AppHandle, state: State<'_, AppState>) -> CmdResult<MediaLibrary> {
    let folders = media_folders(&*db(&state)?);
    Ok(library(&app, folders))
}

#[tauri::command]
pub async fn add_media_folder(app: AppHandle, state: State<'_, AppState>) -> CmdResult<MediaLibrary> {
    let picked = app.dialog().file().set_title("Pilih folder gambar dan video").blocking_pick_folder();
    let db = db(&state)?;
    let mut folders = media_folders(&db);
    if let Some(p) = picked {
        let p = p.into_path().map_err(tauri_err)?.to_string_lossy().into_owned();
        if !folders.contains(&p) {
            folders.push(p);
            db.set_setting(MEDIA_FOLDERS_KEY, &serde_json::to_string(&folders)?)?;
        }
    }
    drop(db);
    Ok(library(&app, folders))
}

#[tauri::command]
pub async fn remove_media_folder(app: AppHandle, state: State<'_, AppState>, folder: String) -> CmdResult<MediaLibrary> {
    let db = db(&state)?;
    let mut folders = media_folders(&db);
    folders.retain(|f| f != &folder);
    db.set_setting(MEDIA_FOLDERS_KEY, &serde_json::to_string(&folders)?)?;
    drop(db);
    Ok(library(&app, folders))
}
