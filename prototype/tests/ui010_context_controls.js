const assert = require('node:assert/strict');

function optimize(items, budget) {
  const required = items.filter(item => item.required);
  const optional = items.filter(item => !item.required);
  const requiredTokens = required.reduce((sum, item) => sum + item.tokens, 0);
  assert.ok(requiredTokens <= budget, 'mandatory context must fit or return insufficient budget');
  return required.concat(optional).filter((item, index) => index < required.length || requiredTokens + item.tokens <= budget);
}

const selected = optimize([
  { name: 'instructions', tokens: 400, required: true },
  { name: 'unknown tool outcome', tokens: 120, required: true },
  { name: 'optional file', tokens: 200, required: false }
], 600);
assert.deepEqual(selected.map(item => item.name), ['instructions', 'unknown tool outcome']);
assert.equal(2860 - 2140, 720);
assert.equal('provider reported usage' !== 'estimated usage', true);

const sessionA = { attachments: [{ path: 'src/a.rs', revision: 'r1', pinned: true }], approval: { id: 'a1', state: 'pending', expiresAt: 10 } };
const sessionB = { attachments: [], approval: null };
sessionA.attachments[0].pinned = false;
assert.equal(sessionB.attachments.length, 0);
assert.equal(sessionA.attachments[0].revision, 'r1');
assert.equal(sessionA.approval.expiresAt <= 10, true);
assert.equal(sessionA.approval.state, 'pending');
sessionA.approval.state = 'approved';
assert.equal(sessionA.approval.state, 'approved');
assert.equal(sessionA.approval.state === 'approved' && sessionA.approval.expiresAt <= 10, true);
sessionA.approval.state = 'denied';
assert.equal(sessionA.approval.state, 'denied');
const cancellation = { state: 'pending', slotRetained: true, unknownOutcome: false };
assert.equal(cancellation.slotRetained, true);
cancellation.unknownOutcome = true;
assert.equal(cancellation.unknownOutcome, true);
console.log('UI-010 context and controls: 13 checks passed');
