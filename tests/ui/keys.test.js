import test from 'node:test';
import assert from 'node:assert/strict';
import { isEditableTarget, keyToAction } from '../../ui/js/keys.js';

const k = (key, extra = {}) => keyToAction({ key, ...extra });

test('navigation keys', () => {
  for (const key of [' ', 'ArrowRight', 'PageDown']) assert.deepEqual(k(key), { type: 'next' });
  for (const key of ['ArrowLeft', 'PageUp', 'Backspace']) assert.deepEqual(k(key), { type: 'prev' });
  assert.deepEqual(k('Enter'), { type: 'goLive' });
  assert.deepEqual(k('3'), { type: 'goto', index: 2 });
  assert.equal(k('0'), null);
});

test('mode keys, case-insensitive', () => {
  assert.deepEqual(k('b'), { type: 'mode', mode: 'black' });
  assert.deepEqual(k('B'), { type: 'mode', mode: 'black' });
  assert.deepEqual(k('.'), { type: 'mode', mode: 'black' });
  assert.deepEqual(k('c'), { type: 'mode', mode: 'clear' });
  assert.deepEqual(k('l'), { type: 'mode', mode: 'logo' });
  assert.deepEqual(k('Escape'), { type: 'normal' });
});

test('typing in a field does not trigger actions, shortcuts still work', () => {
  assert.equal(k('b', { editable: true }), null);
  assert.equal(k(' ', { editable: true }), null);
  assert.deepEqual(k('f', { ctrlKey: true, editable: true }), { type: 'focusSearch' });
  assert.deepEqual(k('S', { metaKey: true }), { type: 'saveSchedule' });
  assert.deepEqual(k('F5', { editable: true }), { type: 'showLive' });
  assert.equal(k('b', { altKey: true }), null);
  assert.equal(k('x', { ctrlKey: true }), null);
  assert.equal(keyToAction(null), null);
});

test('isEditableTarget', () => {
  assert.equal(isEditableTarget({ tagName: 'INPUT', type: 'text' }), true);
  assert.equal(isEditableTarget({ tagName: 'INPUT', type: 'search' }), true);
  assert.equal(isEditableTarget({ tagName: 'INPUT', type: 'checkbox' }), false);
  assert.equal(isEditableTarget({ tagName: 'INPUT', type: 'range' }), false);
  assert.equal(isEditableTarget({ tagName: 'TEXTAREA' }), true);
  assert.equal(isEditableTarget({ tagName: 'DIV', isContentEditable: true }), true);
  assert.equal(isEditableTarget({ tagName: 'BUTTON' }), false);
  assert.equal(isEditableTarget(null), false);
});
