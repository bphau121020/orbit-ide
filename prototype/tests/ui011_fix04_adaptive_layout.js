const assert = require('node:assert/strict');
const fs = require('node:fs');

const view = fs.readFileSync('prototype/js/views-core.js', 'utf8');
const app = fs.readFileSync('prototype/js/app.js', 'utf8');
const shell = fs.readFileSync('prototype/styles/shell.css', 'utf8');
const styles = fs.readFileSync('prototype/styles/views.css', 'utf8');

assert.match(view, /composer-mode-select/);
assert.match(view, /data-action="agent-mode-select"/);
assert.match(app, /agent-mode-select/);
assert.match(shell, /container-type: inline-size/);
assert.match(styles, /container-name: agent-composer/);
assert.match(styles, /@container agent-composer \(max-width: 340px\)/);
assert.match(styles, /grid-template-areas: "mode model more" "attach stop send"/);
assert.match(styles, /\.composer-mode-row \{ display: none; \}/);
assert.match(styles, /\.composer-mode-select \{ display: block/);
assert.match(styles, /\.composer-context-chips \{ display: flex; gap: 4px; flex-wrap: wrap; \}/);
assert.match(styles, /@container agent-panel \(max-width: 360px\)/);
assert.match(styles, /change-review-item summary > \.truncate[\s\S]*white-space: normal/);
assert.match(styles, /overflow-wrap: anywhere/);
console.log('UI-011-FIX-04 adaptive Agent layout: 13 checks passed');
