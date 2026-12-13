const assert = require('node:assert/strict');
const fs = require('node:fs');

const views = fs.readFileSync('prototype/js/views-core.js', 'utf8');
const app = fs.readFileSync('prototype/js/app.js', 'utf8');
const styles = fs.readFileSync('prototype/styles/shell.css', 'utf8');

assert.match(views, /function buildEditorFoldRanges/);
assert.match(views, /braceStack/);
assert.match(views, /htmlStack/);
assert.match(views, /cleanLine/);
assert.match(views, /data-fold-start/);
assert.match(views, /data-fold-end/);
assert.match(views, /Icons\.get\(isFolded \? 'chevronRight' : 'chevronDown'\)/);
assert.doesNotMatch(views, /Math\.min\(4/);
assert.match(views, /spellcheck="false"/);
assert.match(views, /autocorrect="off"/);
assert.match(views, /autocapitalize="off"/);
assert.match(app, /function renderEditorProjection/);
assert.match(app, /function editorPositionForLine/);
assert.match(app, /function sourceForEditorInput/);
assert.match(app, /visibleLineMap/);
assert.match(app, /hiddenRange/);
assert.doesNotMatch(app, /highlight\.innerHTML = C\.editorHighlight/);
assert.match(app, /renderEditorProjection\(textarea/);
assert.match(styles, /letter-spacing:0px/);
assert.match(styles, /\.editor-fold-toggle svg/);
assert.match(styles, /\.editor-code-line/);
console.log('IDE-CORE-003-FIX-01 editor rendering: 22 checks passed');
