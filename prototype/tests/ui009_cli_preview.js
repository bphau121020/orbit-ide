const assert = require('node:assert/strict');

function runPreview(lines, command) {
  let next = lines.slice(-38);
  const normalized = command.trim().toLowerCase();
  const responses = {
    '/help': 'slash commands listed',
    '/model': 'model and quota shown',
    '/diff': 'synthetic diff review',
    '/undo': 'approval required',
    '/stop': 'cancellation requested'
  };
  const output = responses[normalized] || (normalized.charAt(0) === '/' ? 'unknown slash command' : 'synthetic assistant response');
  next.push('> ' + command, output);
  return next.slice(-40);
}

let output = ['boot'];
output = runPreview(output, '/help');
assert.match(output.at(-1), /slash commands/);
output = runPreview(output, 'inspect router');
assert.match(output.at(-1), /synthetic assistant/);
output = runPreview(output, '/undo');
assert.match(output.at(-1), /approval required/);
output = runPreview(output, '/stop');
assert.match(output.at(-1), /cancellation requested/);
for (let index = 0; index < 30; index += 1) output = runPreview(output, '/model');
assert.ok(output.length <= 40);
assert.equal(runPreview(output, '/unknown').at(-1), 'unknown slash command');
console.log('UI-009 CLI preview: 6 checks passed');
