// Operator window: library, schedule, preview, live control and theme editor.
import { invoke, listen } from './api.js';
import { baseName, debounce, KIND_LABEL, MODE_LABEL, moveItem, selectionAfterRemove, snippet, songItem } from './format.js';
import { isEditableTarget, keyToAction } from './keys.js';
import { Stage } from './stage.js';

const $ = (id) => document.getElementById(id);
const DRAFT_KEY = 'mimbar.draftSchedule';

const S = {
  schedule: { id: null, name: 'Ibadah', items: [] },
  dirty: false,
  sel: -1,
  preview: null,
  previewIdx: 0,
  livePres: null,
  liveFrame: null,
  lastSeq: -1,
  theme: null,
  song: null,
  songResults: [],
  songSel: -1,
  bibles: [],
  biblePres: null,
};

const previewStage = new Stage($('previewStage'), { lite: true });
const liveStage = new Stage($('liveStage'), { lite: true });
let themeStage = null;

// ------------------------------------------------------------------ utils

function h(tag, props = {}, ...children) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k === 'class') e.className = v;
    else if (k === 'dataset') Object.assign(e.dataset, v);
    else if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
    else if (v !== undefined && v !== null && v !== false) e.setAttribute(k, v === true ? '' : v);
  }
  for (const c of children.flat()) {
    if (c !== null && c !== undefined && c !== false) e.append(c instanceof Node ? c : String(c));
  }
  return e;
}

function toast(msg, kind = 'info', ms = 3500) {
  const t = h('div', { class: `toast ${kind}` }, msg);
  $('toasts').append(t);
  setTimeout(() => t.classList.add('out'), ms);
  setTimeout(() => t.remove(), ms + 400);
}

/** Run an async action and show any error as a toast. */
async function run(fn) {
  try {
    return await fn();
  } catch (e) {
    toast(typeof e === 'string' ? e : e?.message || String(e), 'error', 5000);
    return undefined;
  }
}

function confirmBox(message, okLabel = 'Ya') {
  return new Promise((resolve) => {
    const dlg = h('dialog', { class: 'modal small' },
      h('form', { method: 'dialog' },
        h('p', { class: 'confirm-text' }, message),
        h('footer', {}, h('button', { value: 'no', class: 'ghost' }, 'Batal'), h('button', { value: 'yes', class: 'primary' }, okLabel))));
    dlg.addEventListener('close', () => {
      resolve(dlg.returnValue === 'yes');
      dlg.remove();
    });
    document.body.append(dlg);
    dlg.showModal();
  });
}

function setDirty(v = true) {
  S.dirty = v;
  $('dirtyDot').hidden = !v;
  localStorage.setItem(DRAFT_KEY, JSON.stringify({ schedule: S.schedule, dirty: v }));
}

// ------------------------------------------------------------------ schedule

function renderSchedule() {
  const list = $('scheduleList');
  list.replaceChildren(
    ...S.schedule.items.map((it, i) =>
      h('li', {
          class: `sched-item${i === S.sel ? ' selected' : ''}${S.livePres && S.liveItem === it ? ' is-live' : ''}`,
          draggable: 'true',
          dataset: { index: i },
          onclick: () => selectItem(i),
          ondblclick: () => selectItem(i).then(() => goLive(0)),
        },
        h('span', { class: `kind ${it.kind}` }, KIND_LABEL[it.kind] || it.kind),
        h('span', { class: 'ellipsis' }, it.title || '(tanpa judul)'))),
  );
  if (!S.schedule.items.length) list.append(h('li', { class: 'empty' }, 'Jadwal kosong. Tambahkan lagu, ayat, teks, atau media dari panel bawah.'));
  $('schedCount').textContent = S.schedule.items.length ? `${S.schedule.items.length} item` : '';
  $('schedName').value = S.schedule.name;
}

async function selectItem(i) {
  if (i < 0 || i >= S.schedule.items.length) return;
  S.sel = i;
  renderSchedule();
  const item = S.schedule.items[i];
  const p = await run(() => invoke('presentation_for', { item }));
  if (S.sel !== i) return; // selection changed while loading
  S.preview = p || null;
  S.previewIdx = 0;
  renderPreview();
}

function addItem(item) {
  S.schedule.items.push(item);
  setDirty();
  selectItem(S.schedule.items.length - 1);
  toast(`Ditambahkan ke jadwal: ${item.title}`);
}

function moveSel(delta) {
  const to = S.sel + delta;
  if (S.sel < 0 || to < 0 || to >= S.schedule.items.length) return;
  S.schedule.items = moveItem(S.schedule.items, S.sel, to);
  S.sel = to;
  setDirty();
  renderSchedule();
}

function removeSel() {
  if (S.sel < 0) return;
  const len = S.schedule.items.length;
  S.schedule.items.splice(S.sel, 1);
  const next = selectionAfterRemove(S.sel, S.sel, len);
  setDirty();
  if (next >= 0) selectItem(next);
  else {
    S.sel = -1;
    S.preview = null;
    renderSchedule();
    renderPreview();
  }
}

// Drag and drop reorder
let dragFrom = -1;
$('scheduleList').addEventListener('dragstart', (e) => {
  const li = e.target.closest('li[data-index]');
  if (!li) return;
  dragFrom = Number(li.dataset.index);
  e.dataTransfer.effectAllowed = 'move';
  e.dataTransfer.setData('text/plain', String(dragFrom));
});
$('scheduleList').addEventListener('dragover', (e) => {
  if (dragFrom >= 0) e.preventDefault();
});
$('scheduleList').addEventListener('drop', (e) => {
  e.preventDefault();
  const li = e.target.closest('li[data-index]');
  const to = li ? Number(li.dataset.index) : S.schedule.items.length - 1;
  if (dragFrom >= 0 && to !== dragFrom) {
    const selItem = S.schedule.items[S.sel];
    S.schedule.items = moveItem(S.schedule.items, dragFrom, to);
    S.sel = S.schedule.items.indexOf(selItem);
    setDirty();
    renderSchedule();
  }
  dragFrom = -1;
});

$('btnUp').onclick = () => moveSel(-1);
$('btnDown').onclick = () => moveSel(1);
$('btnRemove').onclick = removeSel;
$('schedName').addEventListener('input', (e) => {
  S.schedule.name = e.target.value;
  setDirty();
});

async function saveSchedule() {
  const id = await run(() => invoke('save_schedule', { schedule: S.schedule }));
  if (id !== undefined) {
    S.schedule.id = id;
    setDirty(false);
    toast('Jadwal disimpan', 'ok');
  }
}

async function openSchedules() {
  const list = await run(() => invoke('list_schedules'));
  if (!list) return;
  const ul = $('schedFiles');
  ul.replaceChildren(
    ...list.map((s) =>
      h('li', {},
        h('button', { class: 'link', type: 'button', onclick: () => loadSchedule(s.id) },
          h('strong', {}, s.name), ' ', h('span', { class: 'muted' }, `${s.item_count} item · ${new Date(s.updated_at * 1000).toLocaleString('id-ID')}`)),
        h('button', {
          class: 'ghost small danger', type: 'button',
          onclick: async () => {
            if (await confirmBox(`Hapus jadwal "${s.name}"?`, 'Hapus')) {
              await run(() => invoke('delete_schedule', { id: s.id }));
              openSchedules();
            }
          },
        }, 'Hapus'))),
  );
  if (!list.length) ul.append(h('li', { class: 'empty' }, 'Belum ada jadwal tersimpan.'));
  if (!$('schedDialog').open) $('schedDialog').showModal();
}

async function loadSchedule(id) {
  if (S.dirty && !(await confirmBox('Perubahan jadwal sekarang belum disimpan. Buka jadwal lain?', 'Buka'))) return;
  const s = await run(() => invoke('load_schedule', { id }));
  if (!s) return;
  $('schedDialog').close();
  S.schedule = s;
  S.sel = -1;
  S.preview = null;
  setDirty(false);
  renderSchedule();
  renderPreview();
  if (s.items.length) selectItem(0);
}

$('btnSaveSched').onclick = saveSchedule;
$('btnOpenSched').onclick = openSchedules;
$('btnNewSched').onclick = async () => {
  if (S.dirty && !(await confirmBox('Perubahan jadwal sekarang belum disimpan. Buat jadwal baru?', 'Buat baru'))) return;
  S.schedule = { id: null, name: 'Ibadah', items: [] };
  S.sel = -1;
  S.preview = null;
  setDirty(false);
  renderSchedule();
  renderPreview();
};

// ------------------------------------------------------------------ preview & live

function slideCard(slide, i, active, onclick, ondblclick) {
  return h('button', { class: `slide-card${active ? ' active' : ''}`, type: 'button', onclick, ondblclick, title: slide.text },
    h('span', { class: 'slide-num' }, String(i + 1)),
    h('span', { class: 'slide-label ellipsis' }, slide.label || ''),
    h('span', { class: 'slide-text' }, slide.media ? `🖼 ${baseName(slide.media.path)}` : snippet(slide.text, 120)));
}

function renderPreview() {
  const p = S.preview;
  $('previewTitle').textContent = p ? p.title : '';
  $('btnGoLive').disabled = !p || !p.slides.length;
  const grid = $('previewSlides');
  if (!p) {
    grid.replaceChildren(h('div', { class: 'empty' }, 'Pilih item di jadwal untuk melihat slide.'));
    previewStage.show(null);
    return;
  }
  grid.replaceChildren(
    ...p.slides.map((s, i) =>
      slideCard(s, i, i === S.previewIdx,
        () => { S.previewIdx = i; renderPreview(); },
        () => goLive(i))),
  );
  const slide = p.slides[S.previewIdx];
  previewStage.show(slide ? { ...slide, mode: 'normal' } : null);
  grid.querySelector('.active')?.scrollIntoView({ block: 'nearest' });
}

async function goLive(index = S.previewIdx) {
  if (!S.preview || !S.preview.slides.length) return;
  const presentation = S.preview;
  const frame = await run(() => invoke('live_go', { presentation, index }));
  if (frame) {
    S.livePres = presentation;
    S.liveItem = S.schedule.items[S.sel];
    onFrame(frame);
    renderSchedule();
  }
}

function onFrame(frame) {
  if (!frame || frame.seq < S.lastSeq) return;
  S.lastSeq = frame.seq;
  S.liveFrame = frame;
  if (frame.index === null && frame.count === 0) {
    S.livePres = null;
    S.liveItem = null;
  }
  liveStage.show(frame);
  $('liveTitle').textContent = frame.title || '';
  for (const b of document.querySelectorAll('.mode-bar .mode')) b.classList.toggle('on', b.dataset.mode === frame.mode);
  const badge = $('modeBadge');
  badge.hidden = frame.mode === 'normal';
  badge.textContent = MODE_LABEL[frame.mode] || '';
  renderLiveGrid();
}

function renderLiveGrid() {
  const grid = $('liveSlides');
  const p = S.livePres;
  if (!p) {
    grid.replaceChildren(h('div', { class: 'empty' }, 'Belum ada yang live. Pilih slide di Preview lalu tekan Go Live.'));
    return;
  }
  const idx = S.liveFrame?.index;
  grid.replaceChildren(...p.slides.map((s, i) => slideCard(s, i, i === idx, () => liveCmd('live_goto', { index: i }))));
  grid.querySelector('.active')?.scrollIntoView({ block: 'nearest' });
}

const liveCmd = (cmd, args) => run(() => invoke(cmd, args)).then((f) => f && onFrame(f));

$('btnGoLive').onclick = () => goLive();
$('btnNext').onclick = () => liveCmd('live_next');
$('btnPrev').onclick = () => liveCmd('live_prev');
$('btnUnload').onclick = () => liveCmd('live_unload');
for (const b of document.querySelectorAll('.mode-bar .mode')) b.onclick = () => liveCmd('live_toggle', { mode: b.dataset.mode });

// ------------------------------------------------------------------ output window & monitors

async function refreshMonitors() {
  const mons = (await run(() => invoke('list_monitors'))) || [];
  const sel = $('monitorSelect');
  const prev = sel.value;
  sel.replaceChildren(
    h('option', { value: '' }, 'Monitor: otomatis'),
    ...mons.map((m) => h('option', { value: String(m.index) },
      `${m.index + 1}. ${m.name} (${m.width}×${m.height})${m.operator ? ' · operator' : ''}`)),
  );
  if ([...sel.options].some((o) => o.value === prev)) sel.value = prev;
}

async function refreshLiveButton() {
  const visible = await invoke('live_visible').catch(() => false);
  const b = $('btnLiveWin');
  b.textContent = visible ? 'Sembunyikan Live' : 'Tampilkan Live';
  b.classList.toggle('primary', !visible);
  b.classList.toggle('ghost', visible);
}

async function toggleLiveWindow(forceShow = false) {
  const visible = await invoke('live_visible').catch(() => false);
  if (visible && !forceShow) {
    await run(() => invoke('hide_live'));
  } else {
    const v = $('monitorSelect').value;
    const used = await run(() => invoke('show_live', { monitor: v === '' ? null : Number(v) }));
    if (used === null) toast('Cuma ada satu monitor, layar live dibuka sebagai jendela biasa.');
  }
  refreshLiveButton();
}

$('btnLiveWin').onclick = () => toggleLiveWindow();
$('monitorSelect').addEventListener('focus', refreshMonitors);
$('monitorSelect').addEventListener('change', async () => {
  if (await invoke('live_visible').catch(() => false)) toggleLiveWindow(true);
});
window.addEventListener('focus', refreshLiveButton);

// ------------------------------------------------------------------ library tabs

for (const tab of document.querySelectorAll('.tabs .tab')) {
  tab.onclick = () => {
    for (const t of document.querySelectorAll('.tabs .tab')) t.classList.toggle('active', t === tab);
    for (const b of document.querySelectorAll('.tab-body')) b.classList.toggle('active', b.dataset.tab === tab.dataset.tab);
  };
}

// --- songs

async function searchSongs() {
  const q = $('songSearch').value;
  const res = await run(() => invoke('search_songs', { query: q, limit: 300 }));
  if (!res) return;
  S.songResults = res;
  S.songSel = res.findIndex((s) => s.id === S.song?.id);
  renderSongResults();
  $('songCount').textContent = q.trim() ? `${res.length} hasil` : `${res.length} lagu`;
}

function renderSongResults() {
  const ul = $('songResults');
  ul.replaceChildren(
    ...S.songResults.map((s, i) =>
      h('li', { class: i === S.songSel ? 'selected' : '', onclick: () => pickSong(i), ondblclick: () => pickSong(i).then(addSong) },
        h('strong', { class: 'ellipsis' }, s.title),
        h('span', { class: 'muted ellipsis' }, [s.author, s.first_line].filter(Boolean).join(' · ')))),
  );
  if (!S.songResults.length) ul.append(h('li', { class: 'empty' }, $('songSearch').value.trim() ? 'Tidak ada yang cocok.' : 'Belum ada lagu.'));
  ul.querySelector('.selected')?.scrollIntoView({ block: 'nearest' });
}

async function pickSong(i) {
  const s = S.songResults[i];
  if (!s) return;
  S.songSel = i;
  renderSongResults();
  const song = await run(() => invoke('get_song', { id: s.id }));
  if (!song) return;
  S.song = song;
  $('songTitle').textContent = song.title;
  $('songMeta').textContent = [song.author, song.copyright && `© ${song.copyright.replace(/^©\s*/, '')}`, song.ccli && `CCLI #${song.ccli}`, song.verse_order && `Urutan: ${song.verse_order}`].filter(Boolean).join(' · ');
  $('songLyrics').replaceChildren(...song.sections.map((sec) => h('div', { class: 'section' }, h('div', { class: 'section-label' }, sec.label), h('div', { class: 'section-text' }, sec.text))));
  for (const id of ['btnSongEdit', 'btnSongExport', 'btnSongDelete', 'btnSongAdd']) $(id).disabled = false;
}

function clearSongDetail() {
  S.song = null;
  $('songTitle').textContent = 'Pilih lagu';
  $('songMeta').textContent = '';
  $('songLyrics').replaceChildren();
  for (const id of ['btnSongEdit', 'btnSongExport', 'btnSongDelete', 'btnSongAdd']) $(id).disabled = true;
}

function addSong() {
  if (S.song) addItem(songItem(S.song));
}

$('songSearch').addEventListener('input', debounce(searchSongs, 120));
$('songSearch').addEventListener('keydown', (e) => {
  if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
    e.preventDefault();
    const n = Math.max(0, Math.min(S.songResults.length - 1, S.songSel + (e.key === 'ArrowDown' ? 1 : -1)));
    pickSong(n);
  } else if (e.key === 'Enter') {
    e.preventDefault();
    if (S.songSel < 0 && S.songResults.length) pickSong(0).then(addSong);
    else addSong();
  }
});
$('btnSongAdd').onclick = addSong;
$('btnSongNew').onclick = () => openSongEditor(null);
$('btnSongEdit').onclick = () => S.song && openSongEditor(S.song);
$('btnSongExport').onclick = async () => {
  if (S.song && (await run(() => invoke('export_song', { id: S.song.id })))) toast('Lagu diekspor ke OpenLyrics', 'ok');
};
$('btnSongDelete').onclick = async () => {
  if (!S.song || !(await confirmBox(`Hapus lagu "${S.song.title}" dari database?`, 'Hapus'))) return;
  if ((await run(() => invoke('delete_song', { id: S.song.id }))) !== undefined) {
    clearSongDetail();
    searchSongs();
    toast('Lagu dihapus');
  }
};
$('btnSongImport').onclick = async () => {
  const r = await run(() => invoke('import_songs'));
  if (!r) return;
  if (r.imported) toast(`${r.imported} lagu diimpor`, 'ok');
  for (const e of r.errors.slice(0, 5)) toast(e, 'error', 6000);
  searchSongs();
};

// Song editor
let editingId = null;
async function openSongEditor(song) {
  const f = $('songForm');
  f.reset();
  editingId = song?.id ?? null;
  $('songDialogTitle').textContent = song ? 'Edit lagu' : 'Lagu baru';
  if (song) {
    f.title.value = song.title;
    f.author.value = song.author;
    f.copyright.value = song.copyright;
    f.ccli.value = song.ccli;
    f.verse_order.value = song.verse_order;
    f.text.value = (await run(() => invoke('song_text', { id: song.id }))) || '';
  }
  $('songDialog').showModal();
  f.title.focus();
}

$('songForm').addEventListener('submit', async (e) => {
  if (e.submitter?.value !== 'save') return;
  e.preventDefault();
  const f = e.target;
  const form = {
    id: editingId,
    title: f.title.value,
    author: f.author.value,
    copyright: f.copyright.value,
    ccli: f.ccli.value,
    verse_order: f.verse_order.value,
    text: f.text.value,
  };
  const id = await run(() => invoke('save_song', { form }));
  if (id === undefined) return;
  $('songDialog').close();
  toast('Lagu disimpan', 'ok');
  await searchSongs();
  const i = S.songResults.findIndex((s) => s.id === id);
  if (i >= 0) pickSong(i);
  // Refresh preview/schedule titles that point at this song.
  for (const it of S.schedule.items) if (it.kind === 'song' && it.song_id === id) it.title = form.title.trim();
  renderSchedule();
  const cur = S.schedule.items[S.sel];
  if (cur?.kind === 'song' && cur.song_id === id) selectItem(S.sel);
});

// --- bible

async function loadBibles(selectId) {
  S.bibles = (await run(() => invoke('list_bibles'))) || [];
  const sel = $('bibleSelect');
  const prev = selectId ?? Number(sel.value);
  sel.replaceChildren(...S.bibles.map((b) => h('option', { value: String(b.id), title: `${b.name}${b.copyright ? ' · ' + b.copyright : ''}` }, `${b.abbrev} · ${b.name}`)));
  if (!S.bibles.length) sel.append(h('option', { value: '' }, 'Belum ada Alkitab'));
  if (S.bibles.some((b) => b.id === prev)) sel.value = String(prev);
}

const bibleId = () => Number($('bibleSelect').value) || null;

async function lookupBible() {
  const reference = $('bibleRef').value.trim();
  const id = bibleId();
  if (!reference || !id) return;
  const p = await run(() => invoke('bible_lookup', { bibleId: id, reference }));
  S.biblePres = p || null;
  $('btnBibleAdd').disabled = !p;
  $('bibleTitle').textContent = p ? p.title : 'Ketik referensi';
  const info = S.bibles.find((b) => b.id === id);
  $('bibleMeta').textContent = p ? `${p.slides.length} ayat${info?.copyright ? ' · ' + info.copyright : ''}` : '';
  $('bibleVerses').replaceChildren(...(p ? p.slides.map((s) => h('div', { class: 'section' }, h('div', { class: 'section-label' }, s.label), h('div', { class: 'section-text' }, s.text))) : []));
}

async function searchBible() {
  const q = $('bibleSearch').value;
  const id = bibleId();
  const ul = $('bibleResults');
  if (!q.trim() || !id) return ul.replaceChildren();
  const hits = (await run(() => invoke('bible_search', { bibleId: id, query: q }))) || [];
  ul.replaceChildren(...hits.map((v) => h('li', { onclick: () => { $('bibleRef').value = v.reference; lookupBible(); } }, h('strong', {}, v.reference), h('span', { class: 'muted ellipsis' }, v.text))));
  if (!hits.length) ul.append(h('li', { class: 'empty' }, 'Tidak ada ayat yang cocok.'));
}

$('bibleRef').addEventListener('keydown', (e) => {
  if (e.key === 'Enter') {
    e.preventDefault();
    if (S.biblePres && e.ctrlKey) $('btnBibleAdd').click();
    else lookupBible();
  }
});
$('bibleRef').addEventListener('input', debounce(lookupBible, 350));
$('bibleSearch').addEventListener('input', debounce(searchBible, 200));
$('bibleSelect').addEventListener('change', () => { lookupBible(); searchBible(); });
$('btnBibleAdd').onclick = () => {
  if (!S.biblePres) return;
  addItem({ kind: 'bible', bible_id: bibleId(), reference: $('bibleRef').value.trim(), title: S.biblePres.title });
};
$('btnBibleImport').onclick = async () => {
  toast('Memilih file… modul besar bisa butuh beberapa detik untuk diimpor.');
  const info = await run(() => invoke('import_bible'));
  if (info) {
    toast(`${info.abbrev} diimpor: ${info.verse_count} ayat`, 'ok');
    loadBibles(info.id);
  }
};
$('btnBibleDelete').onclick = async () => {
  const b = S.bibles.find((x) => x.id === bibleId());
  if (!b || !(await confirmBox(`Hapus versi ${b.abbrev} (${b.name})?`, 'Hapus'))) return;
  if ((await run(() => invoke('delete_bible', { id: b.id }))) !== undefined) {
    toast(`${b.abbrev} dihapus`);
    loadBibles();
  }
};

// --- text & media

$('btnTextAdd').onclick = () => {
  const title = $('textTitle').value.trim() || 'Teks';
  const text = $('textBody').value;
  if (!text.trim()) return toast('Teksnya masih kosong', 'error');
  addItem({ kind: 'text', title, text });
  $('textTitle').value = '';
  $('textBody').value = '';
};

$('btnMediaAdd').onclick = async () => {
  const path = await run(() => invoke('pick_media', { kind: 'any' }));
  if (path) addItem({ kind: 'media', title: baseName(path), path });
};

async function saveTheme(theme) {
  const saved = await run(() => invoke('set_theme', { theme }));
  if (saved) applyTheme(saved);
  return saved;
}

$('btnMediaBgImage').onclick = async () => {
  const path = await run(() => invoke('pick_media', { kind: 'image' }));
  if (path) saveTheme({ ...S.theme, bg_image: path, bg_video: '' }).then((t) => t && toast('Gambar latar dipasang', 'ok'));
};
$('btnMediaBgVideo').onclick = async () => {
  const path = await run(() => invoke('pick_media', { kind: 'video' }));
  if (path) saveTheme({ ...S.theme, bg_video: path, bg_image: '' }).then((t) => t && toast('Video latar dipasang', 'ok'));
};
$('btnMediaBgClear').onclick = () => saveTheme({ ...S.theme, bg_image: '', bg_video: '' });

// ------------------------------------------------------------------ theme

function applyTheme(t) {
  const linesChanged = S.theme && S.theme.max_lines !== t.max_lines;
  S.theme = t;
  previewStage.setTheme(t);
  liveStage.setTheme(t);
  if (linesChanged && S.sel >= 0) selectItem(S.sel);
}

let themeDraft = null;
const SAMPLE = {
  text: 'Amazing grace! How sweet the sound\nThat saved a wretch like me!\nI once was lost, but now am found;\nWas blind, but now I see.',
  footer: 'Amazing Grace · John Newton',
  mode: 'normal',
};
const NUMERIC = new Set(['font_size', 'font_weight', 'shadow_blur', 'outline', 'padding', 'footer_size', 'bg_dim', 'transition_ms', 'max_lines']);

function fillThemeForm(t) {
  const f = $('themeForm');
  for (const el of f.elements) {
    if (!el.name || !(el.name in t)) continue;
    if (el.type === 'checkbox') el.checked = !!t[el.name];
    else el.value = String(t[el.name]);
  }
  for (const o of f.querySelectorAll('output[data-for]')) o.textContent = String(t[o.dataset.for]);
  for (const c of f.querySelectorAll('code[data-path]')) {
    const p = t[c.dataset.path];
    c.textContent = p ? baseName(p) : '—';
    c.title = p || '';
  }
}

function readThemeForm() {
  const f = $('themeForm');
  const t = { ...themeDraft };
  for (const el of f.elements) {
    if (!el.name || !(el.name in t)) continue;
    if (el.type === 'checkbox') t[el.name] = el.checked;
    else if (el.name === 'line_height') t[el.name] = Number(el.value);
    else if (NUMERIC.has(el.name)) t[el.name] = Math.round(Number(el.value));
    else t[el.name] = el.value;
  }
  return t;
}

function updateThemePreview() {
  themeDraft = readThemeForm();
  for (const o of $('themeForm').querySelectorAll('output[data-for]')) o.textContent = String(themeDraft[o.dataset.for]);
  themeStage.setTheme(themeDraft);
}

$('btnTheme').onclick = () => {
  themeDraft = { ...S.theme };
  fillThemeForm(themeDraft);
  $('themeDialog').showModal();
  if (!themeStage) themeStage = new Stage($('themeStage'), { lite: true });
  themeStage.setTheme(themeDraft);
  themeStage.show(SAMPLE);
};
$('themeForm').addEventListener('input', updateThemePreview);
$('themeForm').addEventListener('click', async (e) => {
  const pick = e.target.closest('[data-pick]');
  const clear = e.target.closest('[data-clear]');
  if (pick) {
    const path = await run(() => invoke('pick_media', { kind: pick.dataset.kind }));
    if (!path) return;
    themeDraft[pick.dataset.pick] = path;
    if (pick.dataset.pick === 'bg_image') themeDraft.bg_video = '';
    if (pick.dataset.pick === 'bg_video') themeDraft.bg_image = '';
  } else if (clear) {
    themeDraft[clear.dataset.clear] = '';
  } else return;
  fillThemeForm(themeDraft);
  themeStage.setTheme(themeDraft);
});
$('themeReset').onclick = () => {
  const keep = { bg_image: themeDraft.bg_image, bg_video: themeDraft.bg_video, logo_path: themeDraft.logo_path };
  themeDraft = { ...DEFAULT_THEME, ...keep };
  fillThemeForm(themeDraft);
  themeStage.setTheme(themeDraft);
};
$('themeForm').addEventListener('submit', async (e) => {
  if (e.submitter?.value !== 'save') return;
  e.preventDefault();
  if (await saveTheme(readThemeForm())) {
    $('themeDialog').close();
    toast('Tema disimpan', 'ok');
  }
});

// Mirrors `Theme::default()` in mimbar-core.
const DEFAULT_THEME = {
  font_family: '"Segoe UI", "Inter", "Noto Sans", "Helvetica Neue", Arial, sans-serif',
  font_size: 88, font_weight: 700, line_height: 1.25, color: '#ffffff', uppercase: false,
  shadow: true, shadow_blur: 12, outline: 0, outline_color: '#000000', align: 'center', valign: 'middle',
  padding: 96, show_footer: true, footer_size: 30, bg_color: '#0b1020', bg_image: '', bg_video: '',
  bg_dim: 35, logo_path: '', transition_ms: 300, max_lines: 4,
};

// ------------------------------------------------------------------ keyboard

document.addEventListener('keydown', (e) => {
  if (document.querySelector('dialog[open]')) return; // dialogs handle their own keys
  const a = keyToAction({ key: e.key, ctrlKey: e.ctrlKey, metaKey: e.metaKey, altKey: e.altKey, editable: isEditableTarget(e.target) });
  if (!a) return;
  // Buttons keep Space/Enter as "click" when focused.
  if ((e.key === ' ' || e.key === 'Enter') && e.target.closest?.('button')) return;
  e.preventDefault();
  switch (a.type) {
    case 'next': return liveCmd('live_next');
    case 'prev': return liveCmd('live_prev');
    case 'goto': return liveCmd('live_goto', { index: a.index });
    case 'mode': return liveCmd('live_toggle', { mode: a.mode });
    case 'normal': return liveCmd('live_set_mode', { mode: 'normal' });
    case 'goLive': return goLive();
    case 'scheduleUp': return selectItem(Math.max(0, S.sel - 1));
    case 'scheduleDown': return selectItem(Math.min(S.schedule.items.length - 1, S.sel + 1));
    case 'focusSearch': {
      document.querySelector('.tab[data-tab="songs"]').click();
      $('songSearch').focus();
      $('songSearch').select();
      return;
    }
    case 'saveSchedule': return saveSchedule();
    case 'showLive': return toggleLiveWindow(true);
  }
});

$('btnHelp').onclick = () => $('helpDialog').showModal();

// ------------------------------------------------------------------ init

async function init() {
  await listen('live-frame', onFrame);
  await listen('theme-changed', (t) => applyTheme(t));
  applyTheme(await invoke('get_theme'));
  onFrame(await invoke('live_frame'));

  try {
    const draft = JSON.parse(localStorage.getItem(DRAFT_KEY) || 'null');
    if (draft?.schedule?.items) {
      S.schedule = draft.schedule;
      setDirty(!!draft.dirty);
    }
  } catch {
    localStorage.removeItem(DRAFT_KEY);
  }
  renderSchedule();
  renderPreview();
  renderLiveGrid();
  await Promise.all([searchSongs(), loadBibles(), refreshMonitors(), refreshLiveButton()]);
  if (S.bibles.length && !$('bibleRef').value) $('bibleRef').placeholder = 'Referensi, contoh: Mzm 23 atau Yoh 3:16';
  if (S.schedule.items.length) selectItem(0);
}

init().catch((e) => toast(String(e), 'error', 8000));
