import test from 'node:test';
import assert from 'node:assert/strict';
import { baseName, moveItem, selectionAfterRemove, snippet, songItem } from '../../ui/js/format.js';

test('moveItem', () => {
  assert.deepEqual(moveItem(['a', 'b', 'c'], 0, 2), ['b', 'c', 'a']);
  assert.deepEqual(moveItem(['a', 'b', 'c'], 2, 0), ['c', 'a', 'b']);
  const src = ['a', 'b'];
  const out = moveItem(src, 0, 5);
  assert.deepEqual(out, ['a', 'b']);
  assert.notEqual(out, src, 'always returns a copy');
});

test('selectionAfterRemove', () => {
  assert.equal(selectionAfterRemove(2, 2, 3), 1, 'removing the last selected item selects the new last');
  assert.equal(selectionAfterRemove(0, 0, 3), 0);
  assert.equal(selectionAfterRemove(2, 0, 3), 1);
  assert.equal(selectionAfterRemove(0, 2, 3), 0);
  assert.equal(selectionAfterRemove(0, 0, 1), -1);
});

test('snippet and baseName', () => {
  assert.equal(snippet('a\n  b\tc'), 'a b c');
  assert.equal(snippet('x'.repeat(10), 5), 'xxxx…');
  assert.equal(snippet(null), '');
  assert.equal(baseName('C:\\Users\\me\\bg.mp4'), 'bg.mp4');
  assert.equal(baseName('/home/me/bg.png'), 'bg.png');
  assert.equal(baseName(''), '');
});

test('songItem matches the Rust ScheduleItem JSON shape', () => {
  assert.deepEqual(songItem({ id: 7, title: 'Lagu' }), { kind: 'song', song_id: 7, title: 'Lagu' });
});
