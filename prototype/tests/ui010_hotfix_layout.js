const assert = require('node:assert/strict');
const fs = require('node:fs');

const shell = fs.readFileSync('prototype/styles/shell.css', 'utf8');
const views = fs.readFileSync('prototype/styles/views.css', 'utf8');
const enhancements = fs.readFileSync('prototype/styles/enhancements.css', 'utf8');
const enhancementCode = fs.readFileSync('prototype/js/enhancements.js', 'utf8');
const ops = fs.readFileSync('prototype/js/views-ops.js', 'utf8');
const core = fs.readFileSync('prototype/js/views-core.js', 'utf8');

assert.match(shell, /\.agent-panel[\s\S]*?min-height:\s*0/);
assert.match(views, /\.agent-conversation-scroll[\s\S]*?overflow-y:\s*auto/);
assert.match(views, /\.agent-composer-wrap[\s\S]*?flex:\s*0 0 auto/);
assert.match(views, /\.composer-input[\s\S]*?max-height:\s*112px[\s\S]*?overflow-y:\s*auto/);
assert.match(enhancements, /\.notification-layer[\s\S]*?top:\s*calc\(var\(--title-bar-height\)/);
assert.match(enhancementCode, /floatingToolbar[\s\S]*?floatingDnd/);
assert.match(ops, /Notifications/);
assert.match(core, /notification|agent-conversation-scroll/);
console.log('UI-010 hotfix layout: 7 checks passed');
