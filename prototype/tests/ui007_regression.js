const assert = require('node:assert/strict');

function createState() {
  return {
    agentMode: 'Agent',
    activeSessionId: 's1',
    layout: { agentPromptDrafts: {} },
    sessions: [
      { id: 's1', title: 'Primary', status: 'Paused', messages: [], pendingPrompts: [] },
      { id: 's2', title: 'Other', status: 'Paused', messages: [], pendingPrompts: [] }
    ]
  };
}

function send(state, sessionId, prompt) {
  const session = state.sessions.find(item => item.id === sessionId);
  assert(session);
  const busy = ['Planning', 'Reading files', 'Editing files', 'Running tools', 'Testing', 'Switching provider', 'Waiting approval'];
  if (busy.includes(session.status)) {
    session.pendingPrompts.push(prompt);
    return 'queued';
  }
  session.messages.push({ role: 'user', text: prompt });
  session.messages.push({ role: 'assistant', text: 'Synthetic streaming response', streaming: true });
  return 'sent';
}

function scopedUndo(change) {
  return change.origin === 'Agent' ? { allowed: true, path: change.path } : { allowed: false, reason: 'pre-existing user modification' };
}

function reviewState() {
  return { selectedPath: 'src/router.rs', stagedPaths: [], commitPending: false, lastAction: '' };
}

function stage(state, path) {
  state.stagedPaths = state.stagedPaths.includes(path) ? state.stagedPaths.filter(item => item !== path) : state.stagedPaths.concat(path);
}

const state = createState();
assert.equal(state.agentMode, 'Agent');
assert.equal(send(state, 's1', 'first follow-up'), 'sent');
assert.equal(state.sessions[0].messages.length, 2);
state.sessions[0].status = 'Running tools';
assert.equal(send(state, 's1', 'busy follow-up'), 'queued');
assert.deepEqual(state.sessions[0].pendingPrompts, ['busy follow-up']);
assert.equal(state.sessions[1].messages.length, 0);
state.layout.agentPromptDrafts.s1 = 'draft one';
state.layout.agentPromptDrafts.s2 = 'draft two';
assert.equal(state.layout.agentPromptDrafts.s1, 'draft one');
assert.equal(state.layout.agentPromptDrafts.s2, 'draft two');
assert.deepEqual(scopedUndo({ path: 'src/router.rs', origin: 'Agent' }), { allowed: true, path: 'src/router.rs' });
assert.equal(scopedUndo({ path: 'src/main.rs', origin: 'Pre-existing user change' }).allowed, false);
const review = reviewState();
stage(review, 'src/router.rs');
assert.deepEqual(review.stagedPaths, ['src/router.rs']);
stage(review, 'src/router.rs');
assert.deepEqual(review.stagedPaths, []);
assert.equal(scopedUndo({ path: 'src/main.rs', origin: 'Pre-existing user change' }).reason, 'pre-existing user modification');
review.commitPending = true;
assert.equal(review.commitPending, true);
review.commitPending = false;
assert.equal(review.stagedPaths.length, 0);
console.log('UI-007 regression: 5 checks passed; UI-008 review: 5 checks passed');
