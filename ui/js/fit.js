// Pure helpers for fitting text. No DOM access, so they run under `node --test`.

/**
 * Largest integer size in [min, max] for which `fits(size)` is true (binary search).
 * Returns `min` when nothing fits. `fits` must be monotonic (bigger = less likely to fit).
 */
export function fitFontSize(max, min, fits) {
  max = Math.floor(max);
  min = Math.floor(min);
  if (max <= min) return min;
  if (fits(max)) return max;
  let lo = min;
  let hi = max - 1;
  let best = min;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    if (fits(mid)) {
      best = mid;
      lo = mid + 1;
    } else {
      hi = mid - 1;
    }
  }
  return best;
}

/** Scale factor to fit a 1920×1080 canvas inside a box, preserving 16:9. */
export function stageScale(width, height, baseW = 1920, baseH = 1080) {
  if (!(width > 0) || !(height > 0)) return 0;
  return Math.min(width / baseW, height / baseH);
}

/** CSS text-shadow for the theme (shadow + optional outline). */
export function textShadow(theme) {
  const parts = [];
  const o = Math.max(0, Math.min(20, theme.outline | 0));
  if (o > 0) {
    const c = theme.outline_color || '#000';
    for (const [x, y] of [[-1, -1], [1, -1], [-1, 1], [1, 1], [0, -1], [0, 1], [-1, 0], [1, 0]]) {
      parts.push(`${x * o}px ${y * o}px 0 ${c}`);
    }
  }
  if (theme.shadow) {
    const b = Math.max(0, theme.shadow_blur | 0);
    parts.push(`0 ${Math.round(b / 3) + 2}px ${b}px rgba(0,0,0,.85)`);
  }
  return parts.length ? parts.join(', ') : 'none';
}
