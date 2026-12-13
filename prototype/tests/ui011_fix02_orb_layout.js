const assert = require('node:assert/strict');
const fs = require('node:fs');

const view = fs.readFileSync('prototype/js/views-core.js', 'utf8');
const enhancement = fs.readFileSync('prototype/js/enhancements.js', 'utf8');
const styles = fs.readFileSync('prototype/styles/views.css', 'utf8');
const orbStyles = fs.readFileSync('prototype/styles/enhancements.css', 'utf8');

assert.match(view, /agent-conversation-scroll[\s\S]*agent-companion-row/);
assert.match(view, /var composerHtml =\n[\s\S]*agent-composer-wrap/);
assert.match(styles, /\.agent-companion-row:not\(:empty\)/);
assert.match(styles, /flex: 0 0 42px/);
assert.match(styles, /\.agent-companion-row \.orb-asset[\s\S]*flex: 0 0 38px/);
assert.match(orbStyles, /\.orb-companion \{[\s\S]*position: static/);
assert.ok(orbStyles.match(/\.orb-companion \{[^}]*\}/g).every(block => !/position: (fixed|absolute)/.test(block)));
assert.match(enhancement, /querySelector\('\.agent-companion-row'\)/);
assert.match(enhancement, /orb\.style\.removeProperty\('right'\)/);
console.log('UI-011-FIX-02 Orb layout: 8 checks passed');
