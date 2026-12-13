const assert = require('node:assert/strict');
const fs = require('node:fs');

const tokens = fs.readFileSync('prototype/styles/tokens.css', 'utf8');
const shell = fs.readFileSync('prototype/styles/shell.css', 'utf8');
const views = fs.readFileSync('prototype/styles/views.css', 'utf8');
const enhancements = fs.readFileSync('prototype/styles/enhancements.css', 'utf8');
const freeze = fs.readFileSync('docs/design/DESIGN_FREEZE.md', 'utf8');

assert.match(tokens, /--bg-canvas:\s*#080809/);
assert.match(tokens, /--bg-surface:\s*#101012/);
assert.match(tokens, /--bg-elevated:\s*#18181A/);
assert.match(tokens, /--border-default:\s*#242427/);
assert.match(tokens, /--text-primary:\s*#E4E4E7/);
assert.match(tokens, /--signature-gradient:/);
assert.match(tokens, /Inter Variable/);
assert.match(tokens, /JetBrains Mono/);
assert.match(shell, /\.app-shell::before[\s\S]*?var\(--signature-gradient\)/);
assert.match(views, /\.agent-conversation[\s\S]*?\.agent-composer-wrap/);
assert.match(enhancements, /prefers-reduced-motion/);
assert.match(freeze, /DRAFT_PENDING_VISUAL_APPROVAL/);
console.log('UI-011 visual system: 12 checks passed');
