import test from 'node:test';
import assert from 'node:assert/strict';
import { fitFontSize, stageScale, textShadow } from '../../ui/js/fit.js';

test('fitFontSize finds the largest size that fits', () => {
  assert.equal(fitFontSize(100, 10, (s) => s <= 63), 63);
  assert.equal(fitFontSize(100, 10, () => true), 100);
  assert.equal(fitFontSize(100, 10, () => false), 10);
  assert.equal(fitFontSize(10, 20, () => true), 20, 'max below min returns min');
});

test('fitFontSize uses few measurements', () => {
  let calls = 0;
  fitFontSize(400, 12, (s) => (calls++, s <= 77));
  assert.ok(calls <= 11, `expected ≤ 11 measurements, got ${calls}`);
});

test('stageScale keeps 16:9 inside the box', () => {
  assert.equal(stageScale(960, 540), 0.5);
  assert.equal(stageScale(960, 1000), 0.5);
  assert.equal(stageScale(2000, 540), 0.5);
  assert.equal(stageScale(0, 540), 0);
  assert.equal(stageScale(NaN, 540), 0);
});

test('textShadow combines outline and shadow', () => {
  assert.equal(textShadow({ shadow: false, outline: 0 }), 'none');
  assert.match(textShadow({ shadow: true, shadow_blur: 12, outline: 0 }), /^0 6px 12px rgba/);
  const o = textShadow({ shadow: false, outline: 2, outline_color: '#123456' });
  assert.equal(o.split(', ').length, 8);
  assert.match(o, /-2px -2px 0 #123456/);
});
