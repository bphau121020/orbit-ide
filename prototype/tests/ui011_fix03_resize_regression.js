const assert = require('node:assert/strict');
const fs = require('node:fs');

const app = fs.readFileSync('prototype/js/app.js', 'utf8');
const state = fs.readFileSync('prototype/js/state.js', 'utf8');
const shell = fs.readFileSync('prototype/js/shell.js', 'utf8');
const css = fs.readFileSync('prototype/styles/shell.css', 'utf8');
const enhancement = fs.readFileSync('prototype/js/enhancements.js', 'utf8');

assert.match(app, /addEventListener\('pointerdown'/);
assert.match(app, /setPointerCapture/);
assert.match(app, /pointercancel/);
assert.match(app, /lostpointercapture/);
assert.match(app, /applyResizeVisual/);
assert.match(app, /Store\.setLayout\(resizePatch\(current\.kind, current\.value\)\)/);
assert.match(app, /lastResizeTap/);
assert.match(app, /resizeLimits/);
assert.match(app, /window\.addEventListener\('resize', clampLayoutToViewport\)/);
assert.match(shell, /aria-valuemin="180" aria-valuemax="420" aria-valuenow/);
assert.match(shell, /aria-valuemin="260" aria-valuemax="640" aria-valuenow/);
assert.match(css, /\.is-resizing[\s\S]*user-select: none/);
assert.match(enhancement, /workspaceLayouts\[projectKey \+ ':' \+ oldMode\]/);
assert.doesNotMatch(app, /addEventListener\('mousemove'/);
console.log('UI-011-FIX-03 workspace resize: 13 checks passed');
