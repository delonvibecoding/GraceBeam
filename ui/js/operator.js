// Operator window: library, schedule, preparation (preview), on-screen (live) and settings.
import { fileSrc, invoke, listen } from './api.js';
import { baseName, debounce, KIND_LABEL, MODE_LABEL, moveItem, selectionAfterRemove, snippet, songItem } from './format.js';
import { isEditableTarget, keyToAction } from './keys.js';
import { Stage } from './stage.js';

const $ = (id) => document.getElementById(id);
const DRAFT_KEY = 'gracebeam.draftSchedule';

const S = {
  schedule: { id: null, name: 'Ibadah', items: [] },
  dirty: false,
  sel: -1,
  preview: null,
  previewIdx: 0,
  livePres: null,
  liveItem: null,
  liveFrame: null,
  lastSeq: -1,
  theme: null,
  song: null,
  songResults: [],
  songSel: -1,
  bibles: [],
  biblePres: null,
  media: { folders: [], files: [], truncated: false },
};

const previewStage = new Stage($('previewStage'), { lite: true });
const liveStage = new Stage($('liveStage'), { lite: true });
let themeStage = null;

// ------------------------------------------------------------------ helpers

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
  const t = h('div', { class: `toast ${kind}`, role: kind === 'error' ? 'alert' : 'status' }, msg);
  $('toasts').append(t);
  setTimeout(() => t.classList.add('out'), ms);
  setTimeout(() => t.remove(), ms + 400);
}

/** Run an async action; show any error as a toast and return undefined. */
async function run(fn) {
  try {
    return await fn();
  } catch (e) {
    toast(typeof e === 'string' ? e : e?.message || String(e), 'error', 6000);
    return undefined;
  }
}

function confirmBox(message, okLabel, cancelLabel = 'Batal') {
  return new Promise((resolve) => {
    const dlg = h('dialog', { class: 'modal small' },
      h('form', { method: 'dialog' },
        h('p', { class: 'confirm-text' }, message),
        h('footer', {}, h('button', { value: 'no' }, cancelLabel), h('button', { value: 'yes', class: 'primary' }, okLabel))));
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

const sameItem = (a, b) => !!a && !!b && JSON.stringify(a) === JSON.stringify(b);

// ------------------------------------------------------------------ schedule

function renderSchedule() {
  const list = $('scheduleList');
  if (!S.schedule.items.length) {
    list.replaceChildren(
      h('li', { class: 'guide' },
        h('p', {}, 'Jadwal masih kosong'),
        h('ol', {},
          h('li', {}, 'Cari lagu atau ayat di bagian bawah.'),
          h('li', {}, 'Klik ', h('strong', {}, 'Tambah ke jadwal'), '.'),
          h('li', {}, 'Klik acaranya di sini, lalu ', h('strong', {}, 'Tayangkan ke layar'), '.'))));
  } else {
    list.replaceChildren(
      ...S.schedule.items.map((it, i) =>
        h('li', {
            class: `sched-item${i === S.sel ? ' selected' : ''}${sameItem(S.liveItem, it) ? ' is-live' : ''}`,
            draggable: 'true',
            tabindex: '0',
            dataset: { index: i },
            title: 'Klik untuk menyiapkan. Klik dua kali untuk langsung tayang. Seret untuk mengubah urutan.',
            onclick: () => selectItem(i),
            ondblclick: () => selectItem(i).then(() => goLive(0)),
          },
          h('span', { class: 'title ellipsis' }, it.title || '(tanpa judul)'),
          h('span', { class: 'kind' }, KIND_LABEL[it.kind] || it.kind))),
    );
  }
  $('schedCount').textContent = S.schedule.items.length ? `${S.schedule.items.length} acara` : '';
  if (document.activeElement !== $('schedName')) $('schedName').value = S.schedule.name;
}

async function selectItem(i) {
  if (i < 0 || i >= S.schedule.items.length) return;
  S.sel = i;
  renderSchedule();
  const item = S.schedule.items[i];
  const p = await run(() => invoke('presentation_for', { item }));
  if (S.sel !== i) return; // the selection changed while loading
  S.preview = p || null;
  S.previewIdx = 0;
  renderPreview();
}

function addItem(item) {
  S.schedule.items.push(item);
  setDirty();
  selectItem(S.schedule.items.length - 1);
  toast(`Ditambahkan ke jadwal: ${item.title}`, 'ok');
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
  if (S.sel < 0) return toast('Pilih dulu acara yang mau dikeluarkan.');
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
    const selected = S.schedule.items[S.sel];
    S.schedule.items = moveItem(S.schedule.items, dragFrom, to);
    S.sel = S.schedule.items.indexOf(selected);
    setDirty();
    renderSchedule();
  }
  dragFrom = -1;
});
$('scheduleList').addEventListener('keydown', (e) => {
  const li = e.target.closest?.('li[data-index]');
  if (li && e.key === 'Enter') {
    e.preventDefault();
    e.stopPropagation();
    selectItem(Number(li.dataset.index));
  }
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
  const fmt = new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium', timeStyle: 'short' });
  $('schedFiles').replaceChildren(
    ...list.map((s) =>
      h('li', {},
        h('button', { class: 'link', type: 'button', onclick: () => loadSchedule(s.id) },
          h('strong', {}, s.name), h('br'), h('span', { class: 'muted' }, `${s.item_count} acara, disimpan ${fmt.format(new Date(s.updated_at * 1000))}`)),
        h('button', { class: 'small', type: 'button', onclick: () => loadSchedule(s.id) }, 'Buka'),
        h('button', {
          class: 'small danger', type: 'button',
          onclick: async () => {
            if (await confirmBox(`Hapus jadwal "${s.name}"? Jadwal yang dihapus tidak bisa dikembalikan.`, 'Hapus jadwal')) {
              await run(() => invoke('delete_schedule', { id: s.id }));
              openSchedules();
            }
          },
        }, 'Hapus'))),
  );
  if (!list.length) $('schedFiles').append(h('li', { class: 'empty' }, 'Belum ada jadwal yang disimpan. Klik Simpan di atas untuk menyimpan jadwal ini.'));
  if (!$('schedDialog').open) $('schedDialog').showModal();
}

async function loadSchedule(id) {
  if (S.dirty && !(await confirmBox('Jadwal yang sekarang belum disimpan. Tetap buka jadwal lain?', 'Buka tanpa menyimpan'))) return;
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
  if (S.dirty && !(await confirmBox('Jadwal yang sekarang belum disimpan. Tetap mulai jadwal baru?', 'Mulai jadwal baru'))) return;
  S.schedule = { id: null, name: 'Ibadah', items: [] };
  S.sel = -1;
  S.preview = null;
  setDirty(false);
  renderSchedule();
  renderPreview();
};

// ------------------------------------------------------------------ preparation and on-screen

function slideCard(slide, i, active, onclick, ondblclick) {
  return h('button', { class: `slide-card${active ? ' active' : ''}`, type: 'button', onclick, ondblclick, title: slide.text || slide.label },
    h('span', { class: 'slide-num' }, String(i + 1)),
    h('span', { class: 'slide-label ellipsis' }, slide.label || ''),
    h('span', { class: 'slide-text' }, slide.media ? baseName(slide.media.path) : snippet(slide.text, 110)));
}

function renderPreview() {
  const p = S.preview;
  $('previewTitle').textContent = p ? p.title : '';
  $('btnGoLive').disabled = !p || !p.slides.length;
  const grid = $('previewSlides');
  if (!p) {
    grid.replaceChildren(h('div', { class: 'empty' }, 'Klik salah satu acara di jadwal. Slide-nya akan muncul di sini untuk dicek dulu sebelum tayang.'));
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
    S.liveItem = S.schedule.items[S.sel] || null;
    onFrame(frame);
    renderSchedule();
    if (!(await invoke('live_visible').catch(() => true))) {
      toast('Slide sudah siap tayang, tapi layar proyektor masih mati. Klik Nyalakan proyektor di kanan atas.', 'info', 6000);
    }
  }
}

function onFrame(frame) {
  if (!frame || frame.seq < S.lastSeq) return;
  S.lastSeq = frame.seq;
  S.liveFrame = frame;
  if (frame.index === null && frame.count === 0) {
    S.livePres = null;
    S.liveItem = null;
    renderSchedule();
  }
  liveStage.show(frame);
  $('liveTitle').textContent = frame.title || '';
  for (const b of document.querySelectorAll('.mode-row .mode')) {
    b.classList.toggle('on', b.dataset.mode === frame.mode);
    b.setAttribute('aria-pressed', String(b.dataset.mode === frame.mode));
  }
  const banner = $('modeBanner');
  banner.hidden = frame.mode === 'normal';
  banner.textContent = MODE_LABEL[frame.mode] || '';
  const count = frame.count || 0;
  $('btnPrev').disabled = !count || frame.index === 0;
  $('btnNext').disabled = !count || frame.index === count - 1;
  renderLiveGrid();
}

function renderLiveGrid() {
  const grid = $('liveSlides');
  const p = S.livePres;
  if (!p) {
    grid.replaceChildren(h('div', { class: 'empty' }, 'Belum ada yang tayang. Pilih slide di Persiapan, lalu klik Tayangkan ke layar.'));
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
for (const b of document.querySelectorAll('.mode-row .mode')) b.onclick = () => liveCmd('live_toggle', { mode: b.dataset.mode });

// ------------------------------------------------------------------ projector window

async function refreshMonitors() {
  const mons = (await run(() => invoke('list_monitors'))) || [];
  const sel = $('monitorSelect');
  const prev = sel.value;
  sel.replaceChildren(
    h('option', { value: '' }, 'Pilih monitor otomatis'),
    ...mons.map((m) => h('option', { value: String(m.index) },
      `Monitor ${m.index + 1} (${m.width}×${m.height})${m.operator ? ', layar ini' : ''}`)),
  );
  if ([...sel.options].some((o) => o.value === prev)) sel.value = prev;
  sel.hidden = mons.length < 2;
}

async function refreshProjector() {
  const visible = await invoke('live_visible').catch(() => false);
  $('projector').classList.toggle('on', visible);
  $('projector').classList.toggle('off', !visible);
  $('projectorText').textContent = visible ? 'Proyektor menyala' : 'Proyektor mati';
  const b = $('btnLiveWin');
  b.textContent = visible ? 'Matikan proyektor' : 'Nyalakan proyektor';
  b.title = visible ? 'Tutup layar proyektor' : 'Nyalakan layar proyektor (F5)';
  b.classList.toggle('primary', !visible);
}

async function toggleProjector(forceShow = false) {
  const visible = await invoke('live_visible').catch(() => false);
  if (visible && !forceShow) {
    await run(() => invoke('hide_live'));
  } else {
    const v = $('monitorSelect').value;
    const used = await run(() => invoke('show_live', { monitor: v === '' ? null : Number(v) }));
    if (used === null) toast('Hanya ada satu monitor, jadi layar proyektor dibuka sebagai jendela biasa. Colok proyektor, lalu klik Nyalakan proyektor lagi.', 'info', 7000);
  }
  refreshProjector();
}

$('btnLiveWin').onclick = () => toggleProjector();
$('monitorSelect').addEventListener('focus', refreshMonitors);
$('monitorSelect').addEventListener('change', async () => {
  if (await invoke('live_visible').catch(() => false)) toggleProjector(true);
});
window.addEventListener('focus', () => { refreshProjector(); refreshMonitors(); });

// ------------------------------------------------------------------ library tabs

function showTab(name) {
  for (const t of document.querySelectorAll('.tabs .tab')) {
    t.classList.toggle('active', t.dataset.tab === name);
    t.setAttribute('aria-selected', String(t.dataset.tab === name));
  }
  for (const b of document.querySelectorAll('.tab-body')) b.classList.toggle('active', b.dataset.tab === name);
  if (name === 'media' && !S.media.loaded) loadMedia();
}
for (const tab of document.querySelectorAll('.tabs .tab')) tab.onclick = () => showTab(tab.dataset.tab);

// --- songs

async function searchSongs() {
  const q = $('songSearch').value;
  const res = await run(() => invoke('search_songs', { query: q, limit: 500 }));
  if (!res) return;
  S.songResults = res;
  S.songSel = res.findIndex((s) => s.id === S.song?.id);
  renderSongResults();
  $('songCount').textContent = q.trim() ? `${res.length} lagu cocok` : `${res.length} lagu`;
}

function renderSongResults() {
  const ul = $('songResults');
  ul.replaceChildren(
    ...S.songResults.map((s, i) =>
      h('li', { class: i === S.songSel ? 'selected' : '', onclick: () => pickSong(i), ondblclick: () => pickSong(i).then(addSong), title: 'Klik dua kali untuk langsung menambah ke jadwal' },
        h('strong', { class: 'ellipsis' }, s.title),
        s.author ? h('span', { class: 'byline ellipsis' }, s.author) : null,
        h('span', { class: 'muted ellipsis' }, s.first_line))),
  );
  if (!S.songResults.length) {
    ul.append(h('li', { class: 'empty' }, $('songSearch').value.trim()
      ? 'Tidak ada lagu yang cocok. Coba kata lain, atau klik Tulis lagu baru.'
      : 'Belum ada lagu. Klik Impor lagu untuk memasukkan lagu dari EasyWorship atau file lain.'));
  }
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
  const meta = [song.author, song.copyright && `Hak cipta: ${song.copyright.replace(/^©\s*/, '')}`, song.ccli && `CCLI ${song.ccli}`].filter(Boolean);
  $('songMeta').replaceChildren(...(meta.length ? meta.map((m) => h('span', {}, m)) : ['Tanpa keterangan penulis']));
  $('songLyrics').replaceChildren(...song.sections.map((sec) => h('div', { class: 'section' }, h('div', { class: 'section-label' }, sec.label), h('div', { class: 'section-text' }, sec.text))));
  for (const id of ['btnSongEdit', 'btnSongExport', 'btnSongDelete', 'btnSongAdd']) $(id).disabled = false;
}

function clearSongDetail() {
  S.song = null;
  $('songTitle').textContent = 'Belum ada lagu yang dipilih';
  $('songMeta').textContent = 'Klik salah satu lagu di daftar untuk melihat liriknya.';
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
    pickSong(Math.max(0, Math.min(S.songResults.length - 1, S.songSel + (e.key === 'ArrowDown' ? 1 : -1))));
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
  if (S.song && (await run(() => invoke('export_song', { id: S.song.id })))) toast('Lagu disimpan ke file', 'ok');
};
$('btnSongDelete').onclick = async () => {
  if (!S.song || !(await confirmBox(`Hapus lagu "${S.song.title}" dari daftar lagu? Lagu yang dihapus tidak bisa dikembalikan.`, 'Hapus lagu'))) return;
  if ((await run(() => invoke('delete_song', { id: S.song.id }))) !== undefined) {
    clearSongDetail();
    searchSongs();
    toast('Lagu dihapus');
  }
};
$('btnSongImport').onclick = async () => {
  toast('Pilih file lagu. Untuk EasyWorship, pilih Songs.db (SongWords.db harus ada di folder yang sama).', 'info', 6000);
  const r = await run(() => invoke('import_songs'));
  if (!r) return;
  if (r.imported) toast(`${r.imported} lagu berhasil diimpor`, 'ok', 5000);
  else if (!r.errors.length) return;
  const skipped = r.errors.length;
  if (skipped) toast(`${skipped} lagu dilewati. Contoh: ${r.errors[0]}`, r.imported ? 'info' : 'error', 8000);
  searchSongs();
};

let editingId = null;
async function openSongEditor(song) {
  const f = $('songForm');
  f.reset();
  editingId = song?.id ?? null;
  $('songDialogTitle').textContent = song ? 'Ubah lagu' : 'Tulis lagu baru';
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
  sel.replaceChildren(...S.bibles.map((b) => h('option', { value: String(b.id) }, `${b.name} (${b.abbrev})`)));
  if (!S.bibles.length) sel.append(h('option', { value: '' }, 'Belum ada Alkitab, klik Tambah versi Alkitab'));
  if (S.bibles.some((b) => b.id === prev)) sel.value = String(prev);
}

const bibleId = () => Number($('bibleSelect').value) || null;

async function lookupBible() {
  const reference = $('bibleRef').value.trim();
  const id = bibleId();
  if (!reference || !id) return;
  let p;
  try {
    p = await invoke('bible_lookup', { bibleId: id, reference });
  } catch (e) {
    p = null;
    $('bibleTitle').textContent = 'Ayat belum ketemu';
    $('bibleMeta').textContent = String(e);
  }
  S.biblePres = p;
  $('btnBibleAdd').disabled = !p;
  $('bibleVerses').replaceChildren(...(p ? p.slides.map((s) => h('div', { class: 'section' }, h('div', { class: 'section-label' }, s.label), h('div', { class: 'section-text' }, s.text))) : []));
  if (p) {
    $('bibleTitle').textContent = p.title;
    const info = S.bibles.find((b) => b.id === id);
    $('bibleMeta').replaceChildren(h('span', {}, `${p.slides.length} ayat`), info?.copyright ? h('span', {}, info.copyright) : null);
  }
}

async function searchBible() {
  const q = $('bibleSearch').value;
  const id = bibleId();
  const ul = $('bibleResults');
  if (!q.trim() || !id) return ul.replaceChildren();
  const hits = (await run(() => invoke('bible_search', { bibleId: id, query: q }))) || [];
  ul.replaceChildren(...hits.map((v) => h('li', { onclick: () => { $('bibleRef').value = v.reference; lookupBible(); } }, h('strong', {}, v.reference), h('span', { class: 'muted ellipsis' }, v.text))));
  if (!hits.length) ul.append(h('li', { class: 'empty' }, 'Tidak ada ayat yang memuat kata itu.'));
}

$('bibleRef').addEventListener('keydown', (e) => {
  if (e.key === 'Enter') {
    e.preventDefault();
    lookupBible();
  }
});
$('bibleRef').addEventListener('input', debounce(lookupBible, 350));
$('bibleSearch').addEventListener('input', debounce(searchBible, 200));
$('bibleSelect').addEventListener('change', () => { lookupBible(); searchBible(); });
for (const chip of document.querySelectorAll('.chip[data-ref]')) {
  chip.onclick = () => { $('bibleRef').value = chip.dataset.ref; lookupBible(); };
}
$('btnBibleAdd').onclick = () => {
  if (!S.biblePres) return;
  addItem({ kind: 'bible', bible_id: bibleId(), reference: $('bibleRef').value.trim(), title: S.biblePres.title });
};
$('btnBibleImport').onclick = async () => {
  toast('Pilih file Alkitab (OSIS atau Zefania XML). File besar butuh beberapa detik.', 'info', 5000);
  const info = await run(() => invoke('import_bible'));
  if (info) {
    toast(`${info.abbrev} berhasil ditambahkan: ${info.verse_count.toLocaleString('id-ID')} ayat`, 'ok', 5000);
    loadBibles(info.id);
  }
};
$('btnBibleDelete').onclick = async () => {
  const b = S.bibles.find((x) => x.id === bibleId());
  if (!b) return;
  if (!(await confirmBox(`Hapus versi ${b.abbrev} (${b.name})? Jadwal yang memakai versi ini tidak bisa menampilkan ayatnya lagi.`, 'Hapus versi'))) return;
  if ((await run(() => invoke('delete_bible', { id: b.id }))) !== undefined) {
    toast(`${b.abbrev} dihapus`);
    loadBibles();
  }
};

// --- free text

$('btnTextAdd').onclick = () => {
  const title = $('textTitle').value.trim() || 'Teks';
  const text = $('textBody').value;
  if (!text.trim()) return toast('Isi teksnya masih kosong.', 'error');
  addItem({ kind: 'text', title, text });
  $('textTitle').value = '';
  $('textBody').value = '';
};

// --- images and videos

async function loadMedia(cmd = 'list_media', args) {
  const lib = await run(() => invoke(cmd, args));
  if (!lib) return;
  S.media = { ...lib, loaded: true };
  renderMedia();
}

function renderMedia() {
  const { folders, files, truncated } = S.media;
  $('mediaFolders').replaceChildren(
    ...folders.map((f) => h('li', { title: f },
      h('span', { class: 'path' }, h('bdi', {}, f)),
      h('button', { class: 'small', type: 'button', title: 'Berhenti memakai folder ini', onclick: () => loadMedia('remove_media_folder', { folder: f }) }, 'Lepas'))),
  );
  if (!folders.length) $('mediaFolders').append(h('li', { class: 'empty' }, 'Belum ada folder.'));
  const q = $('mediaFilter').value.trim().toLowerCase();
  const shown = files.filter((m) => !q || m.name.toLowerCase().includes(q)).slice(0, 400);
  $('mediaGrid').replaceChildren(
    ...shown.map((m) =>
      h('div', { class: 'media-card' },
        h('div', { class: 'media-thumb' }, m.kind === 'image' ? h('img', { src: fileSrc(m.path), alt: '', loading: 'lazy', decoding: 'async' }) : 'Video'),
        h('div', { class: 'media-name ellipsis', title: m.path }, m.name),
        h('div', { class: 'media-actions' },
          h('button', { type: 'button', onclick: () => addItem({ kind: 'media', title: m.name, path: m.path }) }, 'Ke jadwal'),
          h('button', { type: 'button', onclick: () => setBackground(m) }, 'Jadikan latar')))),
  );
  if (!files.length) $('mediaGrid').append(h('div', { class: 'empty' }, folders.length ? 'Folder ini belum berisi gambar atau video yang didukung (JPG, PNG, WEBP, GIF, MP4, WEBM, MOV, M4V, MKV).' : 'Klik Tambah folder untuk menampilkan gambar dan video di sini.'));
  else if (shown.length < files.length) $('mediaGrid').append(h('div', { class: 'empty' }, `Menampilkan ${shown.length} dari ${files.length} file. Ketik nama file untuk menyaring.`));
  if (truncated) toast('Folder ini berisi sangat banyak file. Hanya 3.000 file pertama yang ditampilkan.', 'info', 6000);
}

async function setBackground(m) {
  const t = m.kind === 'video' ? { ...S.theme, bg_video: m.path, bg_image: '' } : { ...S.theme, bg_image: m.path, bg_video: '' };
  if (await saveTheme(t)) toast(`${m.name} dipakai sebagai latar`, 'ok');
}

$('mediaFilter').addEventListener('input', debounce(renderMedia, 120));
$('btnMediaFolder').onclick = () => loadMedia('add_media_folder');
$('btnMediaFile').onclick = async () => {
  const path = await run(() => invoke('pick_media', { kind: 'any' }));
  if (path) addItem({ kind: 'media', title: baseName(path), path });
};
$('btnMediaBgClear').onclick = async () => {
  if (await saveTheme({ ...S.theme, bg_image: '', bg_video: '' })) toast('Latar dikembalikan ke warna polos');
};

// ------------------------------------------------------------------ appearance (theme)

async function saveTheme(theme) {
  const saved = await run(() => invoke('set_theme', { theme }));
  if (saved) applyTheme(saved);
  return saved;
}

function applyTheme(t) {
  const linesChanged = S.theme && S.theme.max_lines !== t.max_lines;
  S.theme = t;
  previewStage.setTheme(t);
  liveStage.setTheme(t);
  if (linesChanged && S.sel >= 0) selectItem(S.sel);
}

// Mirrors `Theme::default()` in gracebeam-core.
const DEFAULT_THEME = {
  font_family: '"Atkinson Hyperlegible Next", "Segoe UI", "Noto Sans", Arial, sans-serif',
  font_size: 88, font_weight: 700, line_height: 1.25, color: '#ffffff', uppercase: false,
  shadow: true, shadow_blur: 12, outline: 0, outline_color: '#000000', align: 'center', valign: 'middle',
  padding: 96, show_footer: true, footer_size: 30, bg_color: '#0b1020', bg_image: '', bg_video: '',
  bg_dim: 35, logo_path: '', transition_ms: 300, max_lines: 4,
};
const SAMPLE = {
  text: 'Amazing grace! How sweet the sound\nThat saved a wretch like me!\nI once was lost, but now am found;\nWas blind, but now I see.',
  footer: 'Amazing Grace (John Newton)',
  mode: 'normal',
};
const NUMERIC = new Set(['font_size', 'font_weight', 'shadow_blur', 'outline', 'padding', 'footer_size', 'bg_dim', 'transition_ms', 'max_lines']);
let themeDraft = null;

function fillThemeForm(t) {
  const f = $('themeForm');
  for (const el of f.elements) {
    if (!el.name || !(el.name in t)) continue;
    if (el.type === 'checkbox') el.checked = !!t[el.name];
    else el.value = String(t[el.name]);
    // A font typed earlier that is not in the list keeps working.
    if (el.tagName === 'SELECT' && el.value !== String(t[el.name])) {
      el.append(h('option', { value: String(t[el.name]) }, String(t[el.name])));
      el.value = String(t[el.name]);
    }
  }
  for (const o of f.querySelectorAll('output[data-for]')) o.textContent = String(t[o.dataset.for]);
  for (const c of f.querySelectorAll('code[data-path]')) {
    const p = t[c.dataset.path];
    c.textContent = p ? baseName(p) : 'Belum ada';
    c.title = p || '';
  }
}

function readThemeForm() {
  const t = { ...themeDraft };
  for (const el of $('themeForm').elements) {
    if (!el.name || !(el.name in t)) continue;
    if (el.type === 'checkbox') t[el.name] = el.checked;
    else if (el.name === 'line_height') t[el.name] = Number(el.value);
    else if (NUMERIC.has(el.name)) t[el.name] = Math.round(Number(el.value));
    else t[el.name] = el.value;
  }
  return t;
}

$('btnTheme').onclick = () => {
  themeDraft = { ...S.theme };
  fillThemeForm(themeDraft);
  $('themeDialog').showModal();
  if (!themeStage) themeStage = new Stage($('themeStage'), { lite: true });
  themeStage.setTheme(themeDraft);
  themeStage.show(SAMPLE);
};
$('themeForm').addEventListener('input', () => {
  themeDraft = readThemeForm();
  for (const o of $('themeForm').querySelectorAll('output[data-for]')) o.textContent = String(themeDraft[o.dataset.for]);
  themeStage.setTheme(themeDraft);
});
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
  themeDraft = { ...DEFAULT_THEME, bg_image: themeDraft.bg_image, bg_video: themeDraft.bg_video, logo_path: themeDraft.logo_path };
  fillThemeForm(themeDraft);
  themeStage.setTheme(themeDraft);
};
$('themeForm').addEventListener('submit', async (e) => {
  if (e.submitter?.value !== 'save') return;
  e.preventDefault();
  if (await saveTheme(readThemeForm())) {
    $('themeDialog').close();
    toast('Tampilan disimpan', 'ok');
  }
});

// ------------------------------------------------------------------ keyboard

document.addEventListener('keydown', (e) => {
  if (document.querySelector('dialog[open]')) return; // dialogs handle their own keys
  const a = keyToAction({ key: e.key, ctrlKey: e.ctrlKey, metaKey: e.metaKey, altKey: e.altKey, editable: isEditableTarget(e.target) });
  if (!a) return;
  // A focused button keeps Space and Enter for clicking it.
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
    case 'focusSearch':
      showTab('songs');
      $('songSearch').focus();
      $('songSearch').select();
      return;
    case 'saveSchedule': return saveSchedule();
    case 'showLive': return toggleProjector(true);
  }
});

$('btnHelp').onclick = () => $('helpDialog').showModal();

// ------------------------------------------------------------------ start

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
  await Promise.all([searchSongs(), loadBibles(), refreshMonitors(), refreshProjector()]);
  if (S.schedule.items.length) selectItem(0);
  if (!localStorage.getItem('gracebeam.seenHelp')) {
    localStorage.setItem('gracebeam.seenHelp', '1');
    $('helpDialog').showModal();
  }
}

init().catch((e) => toast(String(e), 'error', 8000));
