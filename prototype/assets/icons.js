window.Orbit = window.Orbit || {};

window.Orbit.Icons = (function () {
  var map = {
    orbit: '<circle cx="8" cy="8" r="5.5" stroke="currentColor" stroke-width="1.5" fill="none"/><circle cx="8" cy="8" r="1.5" fill="currentColor"/><path d="M3.2 4.5C5.5 2.4 10.5 2.4 12.8 4.5" stroke="currentColor" stroke-width="1.3" fill="none"/>',
    files: '<path d="M2.5 3.5h4l1.2 1.5h5.8v7.5h-11z" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linejoin="round"/>',
    file: '<path d="M4 2.5h5l3 3v8H4z" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linejoin="round"/><path d="M9 2.5v3h3" stroke="currentColor" stroke-width="1.5" fill="none"/>',
    search: '<circle cx="7" cy="7" r="4.2" stroke="currentColor" stroke-width="1.5" fill="none"/><path d="M10.2 10.2L13.5 13.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>',
    agent: '<rect x="2.5" y="3" width="11" height="9" rx="1.5" stroke="currentColor" stroke-width="1.5" fill="none"/><path d="M5.5 7.5h5M8 5v5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>',
    tasks: '<path d="M3 4h10M3 8h7M3 12h5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><path d="M10.5 11.5l1.3 1.3 2.2-2.6" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
    models: '<path d="M3 12V6l5-3 5 3v6l-5 3-5-3z" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linejoin="round"/><path d="M8 3v12" stroke="currentColor" stroke-width="1.2"/>',
    observatory: '<path d="M2.5 12.5V9.5M6 12.5V6.5M9.5 12.5V8M13 12.5V4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>',
    providers: '<rect x="2.5" y="3" width="11" height="4" rx="1" stroke="currentColor" stroke-width="1.5" fill="none"/><rect x="2.5" y="9" width="11" height="4" rx="1" stroke="currentColor" stroke-width="1.5" fill="none"/><circle cx="5" cy="5" r="0.8" fill="currentColor"/><circle cx="5" cy="11" r="0.8" fill="currentColor"/>',
    skills: '<path d="M6 3v3l-2.5 5.5a1 1 0 00.9 1.5h7.2a1 1 0 00.9-1.5L10 6V3M5 3h6" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
    settings: '<circle cx="8" cy="8" r="2.2" stroke="currentColor" stroke-width="1.5" fill="none"/><path d="M8 2.2v1.6M8 12.2v1.6M2.2 8h1.6M12.2 8h1.6M3.9 3.9l1.1 1.1M11 11l1.1 1.1M12.1 3.9L11 5M5 11l-1.1 1.1" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>',
    terminal: '<rect x="2" y="3" width="12" height="10" rx="1.5" stroke="currentColor" stroke-width="1.5" fill="none"/><path d="M4.5 6.5l2 1.5-2 1.5M8 10h3" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
    sidebar: '<rect x="2" y="3" width="12" height="10" rx="1.5" stroke="currentColor" stroke-width="1.5" fill="none"/><path d="M6 3v10" stroke="currentColor" stroke-width="1.5"/>',
    panelRight: '<rect x="2" y="3" width="12" height="10" rx="1.5" stroke="currentColor" stroke-width="1.5" fill="none"/><path d="M10 3v10" stroke="currentColor" stroke-width="1.5"/>',
    panelBottom: '<rect x="2" y="3" width="12" height="10" rx="1.5" stroke="currentColor" stroke-width="1.5" fill="none"/><path d="M2 9.5h12" stroke="currentColor" stroke-width="1.5"/>',
    pin: '<path d="M5 3.5h6M6 3.5v3l-2 2v1h8v-1l-2-2v-3M8 9.5v3" stroke="currentColor" stroke-width="1.4" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
    chevronRight: '<path d="M6 4l4 4-4 4" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
    chevronDown: '<path d="M4 6l4 4 4-4" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
    close: '<path d="M4.5 4.5l7 7M11.5 4.5l-7 7" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>',
    plus: '<path d="M8 3.5v9M3.5 8h9" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>',
    play: '<path d="M5 3.5l7 4.5-7 4.5z" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linejoin="round"/>',
    pause: '<path d="M5.5 4v8M10.5 4v8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>',
    stop: '<rect x="4.5" y="4.5" width="7" height="7" stroke="currentColor" stroke-width="1.5" fill="none"/>',
    refresh: '<path d="M12.5 6.5A4.8 4.8 0 004 5M3.5 9.5A4.8 4.8 0 0012 11M12.5 3.5v3h-3M3.5 12.5v-3h3" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
    check: '<path d="M3.5 8.5l3 3 6-6.5" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
    warning: '<path d="M8 3L2.5 13h11z" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linejoin="round"/><path d="M8 6.8v2.8M8 11.4v.3" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>',
    error: '<circle cx="8" cy="8" r="5.5" stroke="currentColor" stroke-width="1.5" fill="none"/><path d="M6 6l4 4M10 6l-4 4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>',
    lock: '<rect x="4" y="7" width="8" height="6" rx="1" stroke="currentColor" stroke-width="1.5" fill="none"/><path d="M5.5 7V5a2.5 2.5 0 015 0v2" stroke="currentColor" stroke-width="1.5" fill="none"/>',
    bell: '<path d="M4.5 10.5h7l-1-1.5V6a2.5 2.5 0 00-5 0v3zM6.5 12.5h3" stroke="currentColor" stroke-width="1.4" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
    arrowUp: '<path d="M8 12.5v-9M4.5 7L8 3.5 11.5 7" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
    arrowDown: '<path d="M8 3.5v9M4.5 9L8 12.5 11.5 9" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
    folder: '<path d="M2.5 4h4l1.2 1.5h5.8v7h-11z" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linejoin="round"/>',
    git: '<circle cx="5" cy="4.5" r="1.5" stroke="currentColor" stroke-width="1.4" fill="none"/><circle cx="5" cy="11.5" r="1.5" stroke="currentColor" stroke-width="1.4" fill="none"/><circle cx="11" cy="6.5" r="1.5" stroke="currentColor" stroke-width="1.4" fill="none"/><path d="M5 6v4M5 6c0 1.5 6 0.5 6 2" stroke="currentColor" stroke-width="1.4" fill="none"/>',
    home: '<path d="M2.5 7.5L8 3l5.5 4.5v5.5h-3.8V9.5H6.3V13H2.5z" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linejoin="round"/>'
  };

  function get(name, label) {
    var body = map[name] || map.orbit;
    var aria = label ? ' aria-label="' + label + '"' : ' aria-hidden="true"';
    return '<span class="icon"' + aria + '><svg viewBox="0 0 16 16" fill="none">' + body + '</svg></span>';
  }

  return { get: get };
})();
