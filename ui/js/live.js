// Output window: mirrors the backend live state.
import { invoke, listen } from './api.js';
import { keyToAction } from './keys.js';
import { Stage } from './stage.js';

const stage = new Stage(document.getElementById('out'));
let lastSeq = -1;

function apply(frame) {
  if (!frame || frame.seq < lastSeq) return; // ignore stale events
  lastSeq = frame.seq;
  stage.show(frame);
}

async function init() {
  await listen('theme-changed', (t) => stage.setTheme(t));
  await listen('live-frame', apply);
  stage.setTheme(await invoke('get_theme'));
  apply(await invoke('live_frame'));
}

// Keys also work here, in case the output window has focus.
document.addEventListener('keydown', (e) => {
  const a = keyToAction({ key: e.key, ctrlKey: e.ctrlKey, metaKey: e.metaKey, altKey: e.altKey });
  if (!a) return;
  const cmd = {
    next: () => invoke('live_next'),
    prev: () => invoke('live_prev'),
    goto: () => invoke('live_goto', { index: a.index }),
    mode: () => invoke('live_toggle', { mode: a.mode }),
    normal: () => invoke('live_set_mode', { mode: 'normal' }),
  }[a.type];
  if (cmd) {
    e.preventDefault();
    cmd().catch(() => {});
  }
});

init().catch((e) => console.error(e));
