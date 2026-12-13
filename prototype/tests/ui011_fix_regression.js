const assert = require('node:assert/strict');
const fs = require('node:fs');

const view = fs.readFileSync('prototype/js/views-core.js', 'utf8');
const app = fs.readFileSync('prototype/js/app.js', 'utf8');
const state = fs.readFileSync('prototype/js/state.js', 'utf8');
const shell = fs.readFileSync('prototype/styles/shell.css', 'utf8');
const styles = fs.readFileSync('prototype/styles/views.css', 'utf8');
const enhancement = fs.readFileSync('prototype/js/enhancements.js', 'utf8');

assert.match(view, /Agents/);
assert.match(view, /New Agent/);
assert.match(view, /agent-history-toggle/);
assert.match(view, /composer-mode-row/);
assert.match(view, /aria-label="Send message"/);
assert.match(view, /Ask Orbit anything about your code/);
assert.match(view, /agent-context-remove/);
assert.match(styles, /agent-controls-bar \.agent-mode-row/);
assert.match(shell, /min-width: 260px[\s\S]*?max-width: 640px/);
assert.match(state, /state\.agentMode = 'Agent'/);
assert.match(app, /agent-history-toggle/);
assert.match(enhancement, /querySelector\('\.agent-panel:not\(\.is-collapsed\)'\)/);
console.log('UI-011-FIX Agent UX: 12 checks passed');
