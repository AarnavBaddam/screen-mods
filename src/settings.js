const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const $ = id => document.getElementById(id);
let S; // { config, widgets, displays, launchers, autostart, platform, barHeight }
let live = []; // latest items from the island, for the preview and status lines
const statusEls = new Map();

const OS_NAME = { windows: 'Windows', macos: 'macOS', linux: 'login' };
const LAUNCH_DESC = {
  claude: 'Opens the Claude app, or claude.ai if it isn’t installed.',
  codex: 'Opens the Codex app, or chatgpt.com/codex if it isn’t installed.',
  'claude-code': 'Opens a terminal running <code>claude</code>.',
  'codex-cli': 'Opens a terminal running <code>codex</code>.',
  github: 'Opens your GitHub profile.',
};

function el(tag, props = {}, ...kids) {
  const { dataset, ...rest } = props;
  const e = Object.assign(document.createElement(tag), rest);
  if (dataset) Object.assign(e.dataset, dataset);
  e.append(...kids.filter(k => k != null));
  return e;
}

// Descriptions may hold inline <code> from the constants above; never from runtime data.
function desc(html) {
  const s = el('span', { className: 's-desc' });
  s.innerHTML = html;
  return s;
}

let saveTimer;
function save() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => invoke('save_settings', { config: S.config }).catch(e => console.error(e)), 120);
  renderPreview();
}

// ---------- rows ----------

function srow({ title, description, control, search, lead, extra, off }) {
  const text = el('div', { className: 's-text' }, el('span', { className: 's-title', textContent: title }), description, extra);
  const left = lead ? el('div', { className: 's-lead' }, lead, text) : text;
  return el('div', { className: `srow${off ? ' off' : ''}`, dataset: { search: `${title} ${search || ''}`.toLowerCase() } },
    left, el('div', { className: 's-ctrl' }, control));
}

function group(name, rows) {
  return el('section', { className: 'group', dataset: { group: name } }, el('h2', { textContent: name }), el('div', { className: 'rows' }, ...rows));
}

function switchInput(checked, label, onChange) {
  const s = el('input', { type: 'checkbox', className: 'switch', checked });
  s.setAttribute('role', 'switch');
  s.setAttribute('aria-label', label);
  s.addEventListener('change', () => onChange(s.checked));
  return s;
}

function iconBtn(name, label, disabled, onClick) {
  const b = el('button', { type: 'button', className: 'icon-btn', disabled, title: label });
  b.setAttribute('aria-label', label);
  b.append(icon(name));
  b.addEventListener('click', onClick);
  return b;
}

function placementRows() {
  const c = S.config;
  const display = S.displays.find(d => d.id === c.display) || S.displays.find(d => d.primary) || S.displays[0];

  const sel = el('select', { className: 'select' }, ...S.displays.map(d =>
    el('option', { value: d.id, textContent: d.label + (d.primary ? ' (main)' : ''), selected: d === display })));
  sel.setAttribute('aria-label', 'Screen');
  sel.addEventListener('change', () => { c.display = sel.value; render(); save(); });

  const seg = el('div', { className: 'seg', role: 'radiogroup' });
  seg.setAttribute('aria-label', 'Position');
  [['taskbar-right', 'Taskbar right'], ['taskbar-left', 'Taskbar left'], ['top-center', 'Top notch']].forEach(([v, label]) => {
    const id = `pos-${v}`;
    const r = el('input', { type: 'radio', name: 'position', id, value: v, checked: c.position === v });
    r.addEventListener('change', () => { c.position = v; render(); save(); });
    seg.append(r, el('label', { htmlFor: id, textContent: label }));
  });

  const rows = [
    srow({ title: 'Screen', description: desc('Which monitor the bar sits on.'), search: 'monitor display', control: el('span', { className: 'select-wrap' }, sel, icon('down')) }),
    srow({ title: 'Position', description: desc('Top notch shrinks to a thin pill at the top edge, lets clicks through to your tabs, and opens on hover.'), search: 'taskbar notch top pill left right', control: seg }),
  ];
  if (c.position !== 'top-center') {
    const max = Math.max(200, Math.round((display?.width || 1920) - 200));
    const value = el('span', { className: 'range-value', textContent: `${c.offset} px` });
    const range = el('input', { type: 'range', className: 'range', min: 0, max, step: 4, value: Math.min(c.offset, max) });
    range.setAttribute('aria-label', 'Distance from edge');
    const fill = () => range.style.setProperty('--fill', `${(range.value / max) * 100}%`);
    fill();
    range.addEventListener('input', () => { c.offset = Number(range.value); value.textContent = `${c.offset} px`; fill(); save(); });
    const edge = c.position === 'taskbar-left' ? 'left' : 'right';
    rows.push(srow({ title: 'Distance from edge', description: desc(`Space between the bar and the ${edge} edge of the screen.`), search: 'offset gap margin', control: el('div', { className: 'range-wrap' }, range, value) }));
  }
  return rows;
}

// What the widget is reading right now, phrased as source + value rather than repeating its title.
function reading(w, item) {
  if (w.id === 'agents') return item.strip;
  const first = item.panel?.[0];
  if (!first) return item.strip || '';
  if (first.heatmap) return `${first.total} contributions in the last year`;
  if (first.pct != null) return ['claude', 'codex'].includes(w.id) ? `${first.label} window · ${first.pct}% used` : `${first.label} ${first.pct}%`;
  return `${first.label} · ${first.sub}`;
}

function widgetStatus(w, enabled) {
  const item = live.find(i => i.id === w.id);
  if (!enabled) return { cls: '', text: 'Off' };
  if (!item || (!item.panel && !item.error)) return { cls: '', text: 'Starting…' };
  if (item.error) return { cls: 'error', text: item.error };
  return { cls: 'ok', text: `Connected · ${reading(w, item)}` };
}

// `needs` comes from the Rust widget table (trusted constants); backticks become <code>.
function needsDesc(w) {
  if (!w.needs) return desc('Built in. Nothing to sign in to.');
  const safe = w.needs.replace(/[&<>]/g, ch => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[ch]));
  return desc(`Needs ${safe.replace(/`([^`]+)`/g, '<code>$1</code>')}.`);
}

function setStatus(id) {
  const ref = statusEls.get(id);
  if (!ref) return;
  const st = widgetStatus(ref.w, S.config.widgets.includes(id));
  ref.dot.className = `dot ${st.cls}`;
  ref.text.textContent = st.text;
  ref.text.title = st.text;
}

function widgetRows() {
  const c = S.config;
  const order = [...c.widgets.map(id => S.widgets.find(w => w.id === id)).filter(Boolean), ...S.widgets.filter(w => !c.widgets.includes(w.id))];
  statusEls.clear();
  return order.map(w => {
    const on = c.widgets.includes(w.id);
    const idx = c.widgets.indexOf(w.id);
    const dot = el('i', { className: 'dot' });
    const text = el('span');
    statusEls.set(w.id, { w, dot, text });

    const toggle = switchInput(on, `Show ${w.title}`, v => {
      c.widgets = v ? [...c.widgets, w.id] : c.widgets.filter(id => id !== w.id);
      render(); save();
    });

    const barBox = el('input', { type: 'checkbox', checked: on && !w.panelOnly && !c.hiddenInStrip.includes(w.id), disabled: !on || w.panelOnly });
    barBox.addEventListener('change', () => {
      c.hiddenInStrip = barBox.checked ? c.hiddenInStrip.filter(id => id !== w.id) : [...c.hiddenInStrip, w.id];
      save();
    });
    const bar = el('label', { className: `check${!on || w.panelOnly ? ' disabled' : ''}`, title: w.panelOnly ? 'Too big for the bar; shows in the panel' : '' },
      barBox, w.panelOnly ? 'Panel only' : 'In bar');

    const move = dir => {
      const i = c.widgets.indexOf(w.id), j = i + dir;
      [c.widgets[i], c.widgets[j]] = [c.widgets[j], c.widgets[i]];
      render(); save();
      document.querySelector(`[data-search^="${w.title.toLowerCase()}"] [aria-label^="Move ${w.title} ${dir < 0 ? 'up' : 'down'}"]`)?.focus();
    };
    const moves = el('div', { className: 'moves' },
      iconBtn('up', `Move ${w.title} up`, !on || idx === 0, () => move(-1)),
      iconBtn('down', `Move ${w.title} down`, !on || idx === c.widgets.length - 1, () => move(1)));

    const row = srow({
      title: w.title, lead: toggle, off: !on, search: `widget ${w.needs}`,
      description: needsDesc(w),
      extra: el('div', { className: 'status' }, dot, text),
      control: el('div', { className: 's-ctrl' }, bar, moves),
    });
    setTimeout(() => setStatus(w.id));
    return row;
  });
}

function launcherRows() {
  const c = S.config;
  return S.launchers.map(l => srow({
    title: l.label, description: desc(LAUNCH_DESC[l.id] || ''), search: 'launch button open app',
    off: !c.launchers.includes(l.id),
    lead: switchInput(c.launchers.includes(l.id), `Show ${l.label} button`, v => {
      // Keep the canonical order whatever order they were toggled in.
      const want = new Set(v ? [...c.launchers, l.id] : c.launchers.filter(id => id !== l.id));
      c.launchers = S.launchers.map(x => x.id).filter(id => want.has(id));
      render(); save();
    }),
    control: null,
  }));
}

function generalRows() {
  return [srow({
    title: `Start with ${OS_NAME[S.platform] || 'login'}`,
    description: desc('Opens Screen Mods in the background when you sign in.'),
    search: 'autostart startup boot login launch',
    lead: switchInput(S.autostart, 'Start automatically', v => {
      invoke('set_autostart', { enabled: v }).then(() => { S.autostart = v; }).catch(e => { console.error(e); render(); });
    }),
    control: null,
  })];
}

// ---------- preview ----------

function renderPreview() {
  const c = S.config;
  const screen = $('screen');
  const display = S.displays.find(d => d.id === c.display) || S.displays.find(d => d.primary) || S.displays[0];
  const label = display ? display.label.split(' · ')[0] : 'your screen';

  if (c.position === 'top-center') {
    screen.style.height = '92px';
    screen.replaceChildren(
      el('div', { className: 'pv-tabs' }, el('i'), el('i'), el('i')),
      el('div', { className: 'pv-notch' }),
      el('div', { className: 'pv-hint', textContent: 'Hover the pill to open it. Clicks pass through to your tabs.' }));
    $('preview-caption').textContent = `Top notch on ${label}`;
    return;
  }
  // An actual-size slice of the taskbar end the bar is anchored to: pill and offset share one scale.
  const bar = Math.min(S.barHeight || 48, 56);
  const edge = c.position === 'taskbar-left' ? 'left' : 'right';
  screen.style.height = `${bar + 14}px`;
  const pill = el('div', { className: 'pv-pill' });
  const parts = live.filter(w => w.inStrip).map(w =>
    el('span', { className: w.strip && !w.error ? '' : 'dim', textContent: w.error ? `${w.title} —` : (w.strip || `${w.title} …`) }));
  pill.append(...(parts.length ? parts : [el('span', { className: 'dim', textContent: 'Nothing in the bar' })]));
  pill.style.bottom = `${(bar - 30) / 2}px`;
  pill.style[edge] = `${c.offset}px`;
  const taskbar = el('div', { className: 'pv-taskbar' });
  if (edge === 'right') {
    const now = new Date();
    taskbar.append(el('div', { className: 'clock' }, document.createTextNode(now.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' })),
      el('br'), document.createTextNode(now.toLocaleDateString())));
  }
  taskbar.style.height = `${bar}px`;
  screen.replaceChildren(taskbar, pill);
  const past = c.offset + pill.offsetWidth > screen.clientWidth;
  pill.classList.toggle(`clip-${edge === 'right' ? 'left' : 'right'}`, past); // fade the cut edge
  $('preview-caption').textContent = past
    ? `Bar is ${c.offset} px from the ${edge} edge, beyond this ${screen.clientWidth} px preview.`
    : `The ${edge} end of your taskbar on ${label}, actual size, live.`;
}

// ---------- search ----------

function applySearch() {
  const q = $('q').value.trim().toLowerCase();
  let any = false;
  for (const g of document.querySelectorAll('.group')) {
    let hits = 0;
    for (const r of g.querySelectorAll('.srow')) {
      const hit = !q || r.dataset.search.includes(q) || g.dataset.group.toLowerCase().includes(q);
      r.classList.toggle('no-match', !hit);
      hits += hit;
    }
    g.hidden = hits === 0; // empty groups collapse; non-matching rows in a matching group dim
    any ||= hits > 0;
  }
  $('empty').hidden = any;
  $('empty').textContent = `No settings match “${$('q').value.trim()}”.`;
}

// ---------- render ----------

function render() {
  $('list').replaceChildren(
    group('Placement', placementRows()),
    group('Widgets', widgetRows()),
    group('Launch buttons', launcherRows()),
    group('General', generalRows()),
  );
  renderPreview();
  applySearch();
}

$('search-icon').replaceWith(icon('search'));
$('q').addEventListener('input', applySearch);
$('q').addEventListener('keydown', e => { if (e.key === 'Escape') { $('q').value = ''; applySearch(); } });
document.addEventListener('keydown', e => {
  if ((e.key === 'f' && (e.ctrlKey || e.metaKey)) || (e.key === '/' && document.activeElement.tagName !== 'INPUT')) {
    e.preventDefault();
    $('q').focus();
    $('q').select();
  }
});
window.addEventListener('resize', () => S && renderPreview());

listen('update', e => {
  live = e.payload;
  if (!S) return;
  for (const id of statusEls.keys()) setStatus(id);
  renderPreview();
});

Promise.all([invoke('get_settings'), invoke('get_items')]).then(([s, items]) => {
  S = s;
  live = items;
  render();
});
