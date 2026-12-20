// Renders a theme + live frame on a 1920×1080 canvas that scales to its host element.
// Used by the output window and by the small monitors in the operator window.
import { fileSrc } from './api.js';
import { fitFontSize, stageScale, textShadow } from './fit.js';

const BASE_W = 1920;
const BASE_H = 1080;

function el(tag, cls) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  return e;
}

export class Stage {
  /** @param {HTMLElement} host @param {{lite?: boolean}} opts lite = no video playback (operator monitors) */
  constructor(host, opts = {}) {
    this.host = host;
    this.lite = !!opts.lite;
    this.theme = null;
    this.frame = null;
    this.active = 0;
    this.mediaKey = null;

    const s = (this.root = el('div', 'stage'));
    this.bg = s.appendChild(el('div', 'layer bg'));
    this.img = s.appendChild(el('img', 'layer bg-media'));
    this.img.alt = '';
    this.img.decoding = 'async';
    this.video = s.appendChild(el('video', 'layer bg-media'));
    Object.assign(this.video, { muted: true, loop: true, playsInline: true, autoplay: !this.lite, preload: this.lite ? 'metadata' : 'auto' });
    this.video.setAttribute('muted', '');
    this.dim = s.appendChild(el('div', 'layer dim'));
    this.texts = [0, 1].map(() => {
      const wrap = s.appendChild(el('div', 'layer text-wrap'));
      const box = wrap.appendChild(el('div', 'text-box'));
      const text = box.appendChild(el('div', 'text'));
      const footer = wrap.appendChild(el('div', 'footer'));
      return { wrap, box, text, footer };
    });
    this.logo = s.appendChild(el('div', 'layer logo'));
    this.logoImg = this.logo.appendChild(el('img'));
    this.logoImg.alt = '';
    this.black = s.appendChild(el('div', 'layer black'));
    host.appendChild(s);

    for (const m of [this.img, this.video]) m.addEventListener('error', () => m.classList.remove('on'));
    this.img.addEventListener('load', () => this.img.classList.add('on'));
    this.video.addEventListener('loadeddata', () => {
      this.video.classList.add('on');
      if (this.lite) this.video.currentTime = Math.min(0.5, this.video.duration || 0);
    });

    this.ro = new ResizeObserver(() => this.layout());
    this.ro.observe(host);
    this.layout();
  }

  layout() {
    const w = this.host.clientWidth;
    const h = this.host.clientHeight;
    const k = stageScale(w, h, BASE_W, BASE_H);
    this.root.style.transform = `translate(${(w - BASE_W * k) / 2}px, ${(h - BASE_H * k) / 2}px) scale(${k})`;
  }

  setTheme(theme) {
    this.theme = theme;
    const t = theme;
    const st = this.root.style;
    st.setProperty('--fade', `${t.transition_ms | 0}ms`);
    this.bg.style.background = t.bg_color;
    for (const { wrap, box, text, footer } of this.texts) {
      wrap.style.padding = `${t.padding}px`;
      wrap.style.paddingBottom = t.show_footer ? `${t.padding + t.footer_size * 1.8}px` : `${t.padding}px`;
      box.style.justifyContent = { top: 'flex-start', middle: 'center', bottom: 'flex-end' }[t.valign] || 'center';
      Object.assign(text.style, {
        fontFamily: t.font_family,
        fontWeight: String(t.font_weight),
        lineHeight: String(t.line_height),
        color: t.color,
        textAlign: t.align,
        textTransform: t.uppercase ? 'uppercase' : 'none',
        textShadow: textShadow(t),
      });
      Object.assign(footer.style, {
        fontFamily: t.font_family,
        fontSize: `${t.footer_size}px`,
        color: t.color,
        textAlign: t.align,
        left: `${t.padding}px`,
        right: `${t.padding}px`,
        bottom: `${Math.max(16, t.padding / 2)}px`,
        display: t.show_footer ? 'block' : 'none',
        textShadow: t.shadow ? '0 2px 6px rgba(0,0,0,.8)' : 'none',
      });
    }
    this.logoImg.src = t.logo_path ? fileSrc(t.logo_path) : '';
    this.render(true);
  }

  /** @param {object|null} frame LiveFrame-like: {text, footer, media, mode} */
  show(frame) {
    this.frame = frame;
    this.render(false);
  }

  render(themeChanged) {
    if (!this.theme) return;
    const f = this.frame || {};
    const t = this.theme;

    // Background: slide media wins over the theme background.
    let media = f.media || null;
    if (!media && t.bg_video) media = { kind: 'video', path: t.bg_video };
    if (!media && t.bg_image) media = { kind: 'image', path: t.bg_image };
    const key = media ? `${media.kind}:${media.path}` : '';
    if (key !== this.mediaKey) {
      this.mediaKey = key;
      this.img.classList.remove('on');
      this.video.classList.remove('on');
      if (media?.kind === 'image') {
        this.video.removeAttribute('src');
        this.video.load();
        this.img.src = fileSrc(media.path);
      } else if (media?.kind === 'video') {
        this.img.removeAttribute('src');
        this.video.src = fileSrc(media.path);
        if (!this.lite) this.video.play().catch(() => {});
      } else {
        this.img.removeAttribute('src');
        this.video.removeAttribute('src');
        this.video.load();
      }
    }
    this.dim.style.opacity = media && !f.media ? String((t.bg_dim | 0) / 100) : '0';

    // Text: cross-fade between two layers.
    const text = f.text || '';
    const footer = f.footer || '';
    const cur = this.texts[this.active];
    const same = cur.text.textContent === text && cur.footer.textContent === footer;
    if (!same || themeChanged) {
      const next = same ? cur : this.texts[(this.active = 1 - this.active)];
      next.text.textContent = text;
      next.footer.textContent = text ? footer : '';
      this.fit(next);
      if (next !== cur) cur.wrap.classList.remove('on');
    }
    const showText = f.mode !== 'clear' && f.mode !== 'logo' && !!text;
    this.texts[this.active].wrap.classList.toggle('on', showText);
    this.texts[1 - this.active].wrap.classList.remove('on');

    this.logo.classList.toggle('on', f.mode === 'logo' && !!t.logo_path);
    this.black.classList.toggle('on', f.mode === 'black');
  }

  fit(layer) {
    const { box, text } = layer;
    const max = this.theme.font_size;
    if (!text.textContent) return;
    const fits = (size) => {
      text.style.fontSize = `${size}px`;
      return text.scrollHeight <= box.clientHeight + 1 && text.scrollWidth <= box.clientWidth + 1;
    };
    text.style.fontSize = `${fitFontSize(max, 18, fits)}px`;
  }

  destroy() {
    this.ro.disconnect();
    this.video.removeAttribute('src');
    this.video.load();
    this.root.remove();
  }
}
