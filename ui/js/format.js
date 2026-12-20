// Small pure helpers shared by the windows.

export const MODE_LABEL = { black: 'Layar sedang hitam', clear: 'Teks sedang disembunyikan', logo: 'Logo sedang tampil' };

export const KIND_LABEL = { song: 'Lagu', bible: 'Alkitab', text: 'Teks', media: 'Gambar atau video' };

/** Move an element inside a copy of `list`. Out-of-range moves return the list unchanged. */
export function moveItem(list, from, to) {
  if (from < 0 || from >= list.length || to < 0 || to >= list.length || from === to) return list.slice();
  const out = list.slice();
  const [it] = out.splice(from, 1);
  out.splice(to, 0, it);
  return out;
}

/** Index of the selected item after removing `removed` from a list that had `len` items. */
export function selectionAfterRemove(selected, removed, len) {
  const newLen = len - 1;
  if (newLen <= 0) return -1;
  if (selected > removed) return selected - 1;
  if (selected === removed) return Math.min(removed, newLen - 1);
  return selected;
}

/** Short preview of slide text for thumbnails. */
export function snippet(text, max = 90) {
  const t = String(text || '').replace(/\s+/g, ' ').trim();
  return t.length > max ? t.slice(0, max - 1) + '…' : t;
}

/** File name from a path on any OS. */
export function baseName(path) {
  return String(path || '').split(/[\\/]/).pop() || '';
}

/** A schedule item for a song search result. */
export function songItem(song) {
  return { kind: 'song', song_id: song.id, title: song.title };
}

export function debounce(fn, ms) {
  let t;
  return (...args) => {
    clearTimeout(t);
    t = setTimeout(() => fn(...args), ms);
  };
}
