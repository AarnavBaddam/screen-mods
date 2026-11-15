const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const island = document.getElementById('island');
const strip = document.getElementById('strip');
const pill = document.getElementById('pill');
const cardsEl = document.getElementById('cards');
const launchersEl = document.getElementById('launchers');
const settingsLink = document.getElementById('settings-link');

const NOTCH = { w: 150, h: 9 }; // collapsed notch pill at the top edge, CSS px
let cfg = { position: 'taskbar-right', barHeight: 48, launchers: [] };
let items = [];

// Color for a usage percentage (0-100), used by strip text and panel bars.
// TODO(you): pick the thresholds. When should Claude/Codex usage turn amber, and when red?
// Return a CSS color, e.g. 'var(--ok)', 'var(--warn)', 'var(--bad)'. 3-6 lines.
function usageColor(pct) {
  return 'var(--fg)';
}

function el(tag, cls, text) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text != null) e.textContent = text; // textContent only: repo names, PR titles etc. are untrusted
  return e;
}

function iconBtn(name, label, disabled, onClick) {
  const b = el('button', 'icon-btn');
  b.type = 'button';
  b.disabled = disabled;
  b.setAttribute('aria-label', label);
  b.title = label;
  b.append(icon(name));
  b.addEventListener('click', onClick);
  return b;
}

function linkBtn(text, url) {
  const b = el('button', 'link-btn', text);
  b.type = 'button';
  b.append(icon('external'));
  b.addEventListener('click', () => invoke('open_link', { url }).catch(console.error));
  return b;
}

const plural = (n, word) => `${n} ${word}${n === 1 ? '' : 's'}`;

// ---------- layout: tell Rust the window size and where the pill is ----------

let layoutFrame = 0;
function layout() {
  cancelAnimationFrame(layoutFrame);
  layoutFrame = requestAnimationFrame(() => {
    const W = island.offsetWidth;
    const H = island.offsetHeight;
    const notch = cfg.position === 'top-center';
    // offset* ignore transforms, so the rects stay stable mid-animation.
    const r = notch
      ? { x: (W - NOTCH.w) / 2, y: 0, w: NOTCH.w, h: NOTCH.h }
      : { x: pill.offsetLeft, y: pill.offsetTop, w: pill.offsetWidth, h: pill.offsetHeight };
    const collapsedRadii = notch ? [0, 0, 6, 6] : Array(4).fill(r.h / 2);
    const expandedRadii = notch ? [0, 0, 22, 22] : [16, 16, 0, 0]; // grows out of the screen edge
    const set = (k, v) => island.style.setProperty(k, `${v}px`);
    set('--ct', r.y); set('--cr', W - r.x - r.w); set('--cb', H - r.y - r.h); set('--cl', r.x);
    collapsedRadii.forEach((v, i) => set(`--r${i + 1}`, v));
    expandedRadii.forEach((v, i) => set(`--e${i + 1}`, v));
    invoke('report_layout', { layout: { width: W, height: H, collapsed: r, expanded: { x: 0, y: 0, w: W, h: H } } });
  });
}
new ResizeObserver(layout).observe(island);

function applyConfig(c) {
  cfg = c;
  document.body.className = `pos-${c.position}`;
  island.style.setProperty('--bar-h', `${c.barHeight}px`);
  launchersEl.replaceChildren(...c.launchers.map(l => {
    const b = el('button', 'launch');
    b.type = 'button';
    b.append(icon(LAUNCH_ICON[l.id] || 'external'), document.createTextNode(l.label));
    b.addEventListener('click', () => invoke('open_target', { id: l.id }).catch(e => { b.title = String(e); }));
    return b;
  }));
  layout();
}

// ---------- strip ----------

function renderStrip() {
  const parts = items.filter(w => w.inStrip).map(w => {
    if (w.error) {
      const s = el('span', 'item err', `${w.title} —`);
      s.title = w.error;
      return s;
    }
    if (!w.strip) return el('span', 'item dim', `${w.title} …`);
    const s = el('span', 'item', w.strip);
    if (w.pct != null) s.style.color = usageColor(w.pct);
    if (w.alert) s.style.color = 'var(--warn)'; // an agent is waiting on you
    return s;
  });
  pill.replaceChildren(...(parts.length ? parts : [el('span', 'item dim', 'Screen Mods')]));
}

// ---------- cards ----------

function row(r) {
  const d = el('div', 'row');
  const label = el('span', 'label', r.label);
  if (r.state) label.prepend(el('i', `state-dot ${r.state}`)); // agent rows: waiting / working / idle
  d.append(label);
  if (r.pct != null) {
    const bar = el('div', 'bar');
    const fill = el('i');
    fill.style.width = `${Math.min(100, Math.max(0, r.pct))}%`;
    fill.style.background = usageColor(r.pct);
    bar.append(fill);
    d.append(bar, el('span', 'pct', `${r.pct}%`));
  }
  if (r.sub) d.append(el('span', 'sub', r.sub));
  return d;
}

function card(w) {
  const c = el('section', 'card');
  const head = el('div', 'card-head');
  head.append(el('h3', null, w.title));
  c.append(head);
  if (w.error) c.append(el('p', 'err-msg', w.error));
  else if (!w.panel) c.append(el('p', 'muted', 'Loading…'));
  for (const r of w.panel || []) c.append(row(r));
  return c;
}

// ---------- contribution calendar ----------

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const asDate = iso => new Date(`${iso}T12:00:00`);
const fmtDay = iso => asDate(iso).toLocaleDateString([], { month: 'long', day: 'numeric' });
const fmtLong = iso => asDate(iso).toLocaleDateString([], { weekday: 'long', month: 'long', day: 'numeric', year: 'numeric' });

// View state survives the 5-minute widget refreshes.
const hm = { year: null, data: null, loading: false, error: null, selected: null, day: null, dayLoading: false, req: 0 };

function setYear(year) {
  Object.assign(hm, { year, selected: null, day: null, error: null });
  if (year === null) return rebuildHeatmap();
  const req = ++hm.req;
  hm.loading = true;
  rebuildHeatmap();
  invoke('github_calendar', { year })
    .then(v => { if (req === hm.req) hm.data = v.panel[0]; })
    .catch(e => { if (req === hm.req) hm.error = String(e); })
    .finally(() => { if (req === hm.req) { hm.loading = false; rebuildHeatmap(); } });
}

function selectDay(date) {
  if (hm.selected === date) { hm.selected = null; return rebuildHeatmap(); }
  const req = ++hm.req;
  Object.assign(hm, { selected: date, day: null, dayLoading: true });
  rebuildHeatmap();
  invoke('github_day', { date })
    .then(v => { if (req === hm.req) hm.day = v; })
    .catch(e => { if (req === hm.req) hm.day = { error: String(e) }; })
    .finally(() => { if (req === hm.req) { hm.dayLoading = false; rebuildHeatmap(); } });
}

function calendarGrid(data, caption) {
  const grid = el('div', 'hm-grid');
  ['Mon', 'Wed', 'Fri'].forEach((name, i) => {
    const l = el('span', 'hm-day', name);
    l.style.gridRow = String(i * 2 + 3); // rows 3/5/7 = Mon/Wed/Fri (row 1 holds month labels)
    grid.append(l);
  });
  let lastMonth = -1;
  data.heatmap.forEach((week, col) => {
    const month = asDate(week[0].date).getMonth();
    if (month !== lastMonth && col < data.heatmap.length - 2) {
      const m = el('span', 'hm-month', MONTHS[month]);
      m.style.gridColumn = `${col + 2} / span 3`;
      grid.append(m);
      lastMonth = month;
    }
    for (const day of week) {
      const c = el('button', `hm-cell l${day.level}${hm.selected === day.date ? ' selected' : ''}`);
      c.type = 'button';
      c.tabIndex = -1;
      c.style.gridColumn = String(col + 2);
      c.style.gridRow = String(day.weekday + 2);
      c.dataset.date = day.date;
      c.dataset.tip = `${day.count || 'No'} contribution${day.count === 1 ? '' : 's'} on ${fmtDay(day.date)}`;
      c.setAttribute('aria-label', c.dataset.tip);
      grid.append(c);
    }
  });
  const resting = caption.textContent;
  grid.addEventListener('mouseover', e => { if (e.target.dataset.tip) caption.textContent = e.target.dataset.tip; });
  grid.addEventListener('mouseleave', () => { caption.textContent = resting; });
  grid.addEventListener('click', e => { if (e.target.dataset.date) selectDay(e.target.dataset.date); });
  return grid;
}

function statsRow(s) {
  const wrap = el('div', 'hm-stats');
  const stat = (big, small) => { const d = el('div', 'hm-stat'); d.append(el('b', null, big), el('span', null, small)); return d; };
  wrap.append(
    stat(plural(s.longestStreak, 'day'), 'Longest streak'),
    stat(s.busiestDay ? `${s.busiestDay.count}` : '—', s.busiestDay ? `Busiest day · ${fmtDay(s.busiestDay.date)}` : 'Busiest day'),
    stat(s.bestWeekday ? s.bestWeekday.name : '—', 'Best weekday'),
    stat(String(s.activeDays), 'Active days'),
  );
  return wrap;
}

function dayDetail() {
  const d = el('div', 'hm-day-detail');
  const header = el('header');
  header.append(el('h4', null, fmtLong(hm.selected)), iconBtn('close', 'Close day', false, () => selectDay(hm.selected)));
  d.append(header);
  const day = hm.day;
  if (hm.dayLoading) { d.append(el('p', 'muted', 'Loading…')); return d; }
  if (day?.error) { d.append(el('p', 'err-msg', day.error)); return d; }
  const parts = [plural(day.commits, 'commit'), plural(day.prs.length, 'pull request'), plural(day.issues.length, 'issue')];
  if (day.reviews) parts.push(plural(day.reviews, 'review'));
  d.append(el('p', 'muted', parts.join(' · ')));
  const list = (title, rows) => {
    if (!rows.length) return;
    d.append(el('p', 'day-kind', title));
    const ul = el('ul', 'day-list');
    for (const r of rows) {
      const li = el('li');
      li.append(linkBtn(r.text, r.url));
      if (r.count) li.append(el('span', 'count', r.count));
      ul.append(li);
    }
    d.append(ul);
  };
  list('Repositories', day.repos.map(r => ({ text: r.name, url: r.url, count: plural(r.count, 'commit') })));
  list('Pull requests', day.prs.map(p => ({ text: p.title, url: p.url })));
  list('Issues', day.issues.map(i => ({ text: i.title, url: i.url })));
  if (!day.commits && !day.prs.length && !day.issues.length && !day.reviews) {
    d.append(el('p', 'muted', 'Nothing GitHub can show for this day. Private work may still count in the calendar.'));
  }
  d.append(linkBtn('Open this day on GitHub', day.url));
  return d;
}

function heatmapCard(w) {
  const c = el('section', 'card full');
  const head = el('div', 'card-head');
  head.append(el('h3', null, w.title));
  c.append(head);
  if (w.error) { c.append(el('p', 'err-msg', w.error)); return c; }
  const live = w.panel?.[0];
  if (!live) { c.append(el('p', 'muted', 'Loading…')); return c; }

  const years = [null, ...(live.years || [])]; // null = last 12 months; API lists years newest first
  const idx = Math.max(0, years.indexOf(hm.year));
  const nav = el('div', 'year-nav');
  nav.append(
    iconBtn('left', 'Earlier year', idx >= years.length - 1, () => setYear(years[idx + 1])),
    el('span', null, hm.year ?? 'Last 12 months'),
    iconBtn('right', 'Later year', idx === 0, () => setYear(years[idx - 1])),
  );
  head.append(nav);

  const data = hm.year === null ? live : hm.data;
  if (hm.loading || hm.error || !data) { c.append(el('p', hm.error ? 'err-msg' : 'muted', hm.error || 'Loading…')); return c; }

  const caption = el('span', null, `${data.total} contributions in ${hm.year ?? 'the last year'}`);
  const legend = el('span', 'hm-legend', 'Less');
  for (let l = 0; l <= 4; l++) legend.append(el('i', `l${l}`));
  legend.append(document.createTextNode('More'));
  const foot = el('div', 'hm-foot');
  const url = hm.year ? `https://github.com/${data.login}?tab=overview&from=${hm.year}-01-01&to=${hm.year}-12-31` : `https://github.com/${data.login}`;
  foot.append(caption, legend, linkBtn('Open on GitHub', url));

  c.append(calendarGrid(data, caption), foot, statsRow(data.stats));
  if (hm.selected) c.append(dayDetail());
  return c;
}

// Cards rebuild only when their data changes, so a 3-second System tick doesn't reset the calendar.
const cardCache = new Map();
function renderCards() {
  const nodes = items.map(w => {
    const key = JSON.stringify(w);
    let c = cardCache.get(w.id);
    if (!c || c.key !== key) {
      c = { key, el: w.id === 'heatmap' ? heatmapCard(w) : card(w) };
      cardCache.set(w.id, c);
    }
    return c.el;
  });
  cardsEl.classList.toggle('wide', items.some(w => w.id === 'heatmap' && w.panel));
  cardsEl.replaceChildren(...nodes);
}

function rebuildHeatmap() {
  cardCache.delete('heatmap');
  renderCards();
}

function update(next) {
  items = next;
  renderStrip();
  renderCards();
  layout();
}

// ---------- wiring ----------

settingsLink.append(icon('sliders'), document.createTextNode('Settings'));
settingsLink.addEventListener('click', () => invoke('open_settings'));

listen('update', e => update(e.payload));
listen('island', e => island.classList.toggle('open', e.payload));
listen('island-config', e => applyConfig(e.payload));
Promise.all([invoke('get_island_config'), invoke('get_items')]).then(([c, its]) => {
  applyConfig(c);
  update(its);
});
document.fonts.ready.then(layout);
