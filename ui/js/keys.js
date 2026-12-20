// Keyboard → action mapping. Pure, testable with plain objects.

/**
 * @param {{key:string, ctrlKey?:boolean, metaKey?:boolean, altKey?:boolean, editable?:boolean}} e
 * @returns {null | {type:string, index?:number}}
 */
export function keyToAction(e) {
  if (!e || typeof e.key !== 'string' || e.altKey) return null;
  const key = e.key;
  const lower = key.length === 1 ? key.toLowerCase() : key;
  if (e.ctrlKey || e.metaKey) {
    if (lower === 'f') return { type: 'focusSearch' };
    if (lower === 's') return { type: 'saveSchedule' };
    return null;
  }
  if (key === 'F5') return { type: 'showLive' };
  if (e.editable) return null;
  switch (key) {
    case ' ':
    case 'ArrowRight':
    case 'PageDown':
      return { type: 'next' };
    case 'ArrowLeft':
    case 'PageUp':
    case 'Backspace':
      return { type: 'prev' };
    case 'Enter':
      return { type: 'goLive' };
    case 'Escape':
      return { type: 'normal' };
    case 'ArrowUp':
      return { type: 'scheduleUp' };
    case 'ArrowDown':
      return { type: 'scheduleDown' };
    case 'Home':
      return { type: 'goto', index: 0 };
    case '.':
      return { type: 'mode', mode: 'black' };
  }
  if (lower === 'b') return { type: 'mode', mode: 'black' };
  if (lower === 'c') return { type: 'mode', mode: 'clear' };
  if (lower === 'l') return { type: 'mode', mode: 'logo' };
  if (/^[1-9]$/.test(key)) return { type: 'goto', index: Number(key) - 1 };
  return null;
}

/** True when the event target is a text field, so plain keys must not trigger actions. */
export function isEditableTarget(t) {
  if (!t) return false;
  if (t.isContentEditable) return true;
  const tag = (t.tagName || '').toUpperCase();
  if (tag === 'TEXTAREA' || tag === 'SELECT') return true;
  if (tag === 'INPUT') {
    const type = (t.type || 'text').toLowerCase();
    return !['button', 'checkbox', 'radio', 'range', 'color', 'submit', 'reset'].includes(type);
  }
  return false;
}
