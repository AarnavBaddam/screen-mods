// One stroke icon set (24px grid, 1.75 stroke) shared by the island and settings.
const ICON_PATHS = {
  claude: '<path d="M12 3.5v17M3.5 12h17M6 6l12 12M18 6 6 18"/>',
  codex: '<path d="M12 2.75 20 7.4v9.2l-8 4.65-8-4.65V7.4z"/><path d="m9.5 10-2 2 2 2M14.5 10l2 2-2 2"/>',
  terminal: '<rect x="3" y="4.5" width="18" height="15" rx="2.5"/><path d="m7 9.5 3 2.5-3 2.5M12.5 15h4.5"/>',
  github: '<circle cx="6" cy="5.5" r="2.25"/><circle cx="6" cy="18.5" r="2.25"/><circle cx="18" cy="8" r="2.25"/><path d="M6 7.75v8.5M18 10.25c0 4.5-7 3.25-11.2 6.6"/>',
  up: '<path d="m6 15 6-6 6 6"/>',
  down: '<path d="m6 9 6 6 6-6"/>',
  left: '<path d="m15 6-6 6 6 6"/>',
  right: '<path d="m9 6 6 6-6 6"/>',
  external: '<path d="M14 4h6v6M20 4l-8.5 8.5M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/>',
  search: '<circle cx="11" cy="11" r="6.5"/><path d="m20 20-4.2-4.2"/>',
  sliders: '<path d="M4 6h9M17 6h3M4 12h3M11 12h9M4 18h11M19 18h1"/><circle cx="15" cy="6" r="2"/><circle cx="9" cy="12" r="2"/><circle cx="17" cy="18" r="2"/>',
  close: '<path d="M6 6l12 12M18 6 6 18"/>',
};

const LAUNCH_ICON = { claude: 'claude', codex: 'codex', 'claude-code': 'terminal', 'codex-cli': 'terminal', github: 'github' };

function icon(name) {
  const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  s.setAttribute('viewBox', '0 0 24 24');
  s.setAttribute('class', 'icon');
  s.setAttribute('aria-hidden', 'true');
  s.innerHTML = ICON_PATHS[name] || ''; // static markup from this file only
  return s;
}
