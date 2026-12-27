'use strict';
const byId = id => document.getElementById(id);
const node = (tag, text = '', style = '') => {
  const element = document.createElement(tag);
  element.textContent = text;
  element.className = style;
  return element;
};
const button = (label, action, style) => {
  const element = node('button', label, style);
  element.onclick = action;
  return element;
};
const titles = {groq:'Groq', openrouter:'OpenRouter'};
const listings = new Map();
let csrf = '', sequence = 0, state, busy = false, pending, expiry;
function notice(message, error = false) {
  byId('notice').classList.toggle('error', error);
  byId('notice').textContent = message;
}
function lock() {
  clearTimeout(expiry);
  csrf = '';
  state = pending = null;
  listings.clear();
  byId('editor').close();
  byId('key').value = '';
  byId('actions').hidden = byId('app').hidden = byId('login').hidden = true;
  for (const id of ['cards','activity','sessions','models','routing','policy']) byId(id).replaceChildren();
  notice('Locked. Open Control Center in Orbit to get a new code.');
}
async function api(path, payload) {
  const headers = {};
  if (csrf) headers['X-Orbit-CSRF'] = csrf;
  if (payload) {
    headers['Content-Type'] = 'application/json';
    if (csrf) headers['X-Orbit-Sequence'] = String(++sequence);
  }
  const response = await fetch('/api/' + path, {
    method:payload ? 'POST' : 'GET', headers, body:JSON.stringify(payload), redirect:'error', cache:'no-store'
  });
  const result = await response.json();
  if (response.status === 401 && csrf) {
    lock();
    throw new Error('Session invalid. Open Control Center again in Orbit.');
  }
  if (!response.ok) throw new Error(result.error || 'Request refused.');
  return result;
}
async function run(action) {
  if (busy) return;
  busy = true;
  document.querySelectorAll('button').forEach(b => b.disabled = true);
  byId('app').setAttribute('aria-busy','true');
  notice('Working…');
  try {
    const result = await action();
    if (result !== undefined) notice(result);
  } catch (error) {
    notice(error instanceof TypeError ? 'Connection lost. Reopen Control Center in Orbit.' : error.message, true);
  } finally {
    document.querySelectorAll('button').forEach(b => b.disabled = false);
    byId('app').setAttribute('aria-busy','false');
    busy = false;
  }
}
function providerDialog(id, action) {
  if (busy) return;
  const name = titles[id];
  const [label, description] = {
    save:['Save key','This key is saved locally for this profile. No request will be sent.'],
    update:['Update key','Replace the saved key for this profile. Inference requires separate authorization.'],
    remove:['Remove key','Remove this profile’s saved API key. This does not revoke the key at the provider.'],
    discover:['Test and discover','Send the saved key once to the ' + name + ' model list endpoint over HTTPS. No prompts or files are sent. A response does not prove free eligibility or sufficient quota.']
  }[action];
  pending = {provider:id,action};
  byId('dialog-title').textContent = name + ' · ' + label;
  byId('description').textContent = description;
  byId('confirm').textContent = label;
  byId('key').value = '';
  const needsKey = ['save','update'].includes(action);
  byId('key').required = needsKey;
  byId('key-label').hidden = !needsKey;
  byId('editor').showModal();
  byId(needsKey ? 'key' : 'cancel').focus();
}
byId('cancel').onclick = () => byId('editor').close();
byId('editor').onclose = () => { pending = null; byId('key').value = ''; };
byId('edit').onsubmit = event => {
  event.preventDefault();
  if (!pending || busy) return;
  const {provider,action} = pending;
  const body = {provider};
  if (action === 'discover') body.allow_model_list = true;
  else if (action === 'remove') body.confirm_remove = true;
  else body.key = byId('key').value;
  byId('key').value = '';
  byId('editor').close();
  run(async () => {
    listings.delete(provider);
    renderModels();
    const result = await api('provider/' + action, body);
    if (action === 'discover') {
      listings.set(provider,result.models);
      renderModels();
      return titles[provider] + ' returned ' + result.models.length + ' models. No dispatch authorized.';
    }
    await refresh();
    return titles[provider] + (action === 'remove' ? ' key removed.' : ' key saved locally.');
  });
};
function providerCard(p) {
  const card = node('article','','panel');
  const header = node('div','','row');
  const available = typeof p.key_saved === 'boolean';
  header.append(node('h3',titles[p.id]),node('span',available ? p.key_saved ? 'Key saved' : 'No key' : 'Unavailable','badge'));
  card.append(header,node('p',p.state === 'offline-fixture' ? 'Offline fixture · no live inference' :
    available ? p.model_count + ' registered models · ' + (p.key_saved ? 'Separate grant required' : 'No key in this profile') : 'Key management unavailable in this profile.'));
  const actions = node('div','','actions');
  const add = (text, action, style) => actions.append(button(text,() => providerDialog(p.id,action),style));
  if (p.key_saved) {
    add('Test and discover','discover','primary');
    add('Update','update');
    add('Remove','remove','danger');
  } else if (available) add('Configure','save','primary');
  card.append(actions);
  return card;
}
function preference(model) {
  const session = state.selected_session;
  run(async () => {
    await api('preference',{session,provider:model?.provider,model:model?.id ?? null});
    await refresh();
    return 'Routing preference saved for session ' + session + '. No request sent.';
  });
}
function renderModels() {
  if (!state) return;
  const models = byId('models');
  const q = byId('search').value.trim().toLowerCase();
  const free = byId('free').checked;
  const selected = state.sessions.find(s=>s.id===state.selected_session)?.preferred_model;
  const entries = state.models.slice();
  for (const [provider, list] of listings) {
    for (const row of list) {
      if (!state.models.some(m=>m.provider===provider && m.id===row.id)) entries.push({...row,provider,listed:true});
    }
  }
  models.replaceChildren();
  for (const m of entries) {
    if (!(m.provider+' '+m.id).toLowerCase().includes(q) || (free && (!m.zero_cost_eligible || m.cost!=='VerifiedFree' || m.fixture))) continue;
    const row=node('div','','row');
    const title=node('div');
    title.append(node('strong',m.id));
    const info = m.listed ? (m.active===false?'Inactive':'Listed')+' · capability, quota and cost unverified' :
      m.fixture ? 'Offline fixture · simulated chat' : [m.availability,m.cost,m.cost_freshness,...m.capabilities].join(' · ');
    title.append(node('p',m.provider+' · '+info+(m.context_limit ? ' · '+m.context_limit+' context' : '')));
    row.append(title);
    if (m.zero_cost_eligible && Number.isSafeInteger(state.selected_session)) {
      const active=selected===m.provider+':'+m.id;
      row.append(button(active?'Clear preference':'Use in session',()=>preference(active?null:m),active?'ok':''));
    } else row.append(node('span',m.zero_cost_eligible?'Open an Agent session':'Not authorized','badge'));
    models.append(row);
  }
  if (!models.childElementCount) models.append(node('p',entries.length ? 'No models match these filters.' : 'No registered models. Configure a provider and test its model list.'));
}
function summary(title, text) {
  const el = node('article','','panel');
  el.append(node('h3',title),node('p',text));
  return el;
}
async function refresh() {
  const data = await api('state');
  if (!csrf) return;
  state = data;
  const {providers,observatory:o,skills_mcp:s,security,selected_session,routing} = state;
  byId('cards').replaceChildren(...providers.filter(p=>p.adapter_available).map(providerCard));
  byId('unsupported').textContent = providers.filter(p=>!p.adapter_available).map(p=>p.id).join(', ') + ' · no connected adapter.';
  renderModels();
  const current = state.sessions.find(s=>s.id===selected_session);
  byId('routing').textContent = (current ? 'Session '+current.id+' · preference '+(current.preferred_model||'automatic') : 'Open an Agent session to select a model.') +
    (routing ? ' · last route '+(routing.selected||routing.state)+' · excluded '+routing.exclusions : ' · No routing history');
  const quota=o.quotas.map(q=>(q.provider||'Shared')+' · '+q.state+' · '+q.freshness+' · '+(q.remaining_requests??'—')+' requests · '+(q.remaining_tokens??'—')+' tokens').join(' / ');
  byId('activity').replaceChildren(
    summary('Requests', (o.request_lifecycle||'Idle')+' · '+(o.requests??'—')+' retained · '+(o.tokens??'—')+' tokens'),
    summary('Quota',quota||'No verified observations'),
    summary('Recovery',o.journal_entries+' journal entries · '+o.checkpoint_entries+' checkpoints · '+o.changes+' changes'),
    summary('Skills and MCP',s.active+' of '+s.skills+' skills active · '+s.ready+' of '+s.mcp_servers+' servers ready. Isolated local calls require approval.')
  );
  byId('sessions').replaceChildren(...state.sessions.map(s=>{
    const row=node('div','','row');
    row.append(node('strong','Session '+s.id+' · '+s.mode+(s.id===selected_session?' · Active':'')),node('span',s.turn_count+' turns · '+s.context_file_count+' files · '+(s.latest_request?.lifecycle||'Idle')));
    return row;
  }));
  if (!state.sessions.length) byId('sessions').textContent='No sessions yet.';
  byId('policy').textContent='Loopback '+security.bind+' · Zero Cost Lock '+(security.zero_cost_lock?'on':'off')+' · Hosted AI '+(security.hosted_ai_enabled?'on':'off')+' · Paid fallback '+(security.automatic_paid_fallback?'on':'off')+'. Model selection never authorizes external dispatch.';
  return '';
}
byId('unlock').onsubmit = event => {
  event.preventDefault();
  run(async () => {
    const request=api('session',{code:byId('code').value});
    byId('code').value='';
    const result=await request;
    csrf=result.csrf;
    expiry=setTimeout(lock,result.expires_in*1000);
    byId('login').hidden=true;
    byId('actions').hidden=false;
    byId('refresh').focus();
    await refresh();
    byId('app').hidden=false;
    return '';
  });
};
byId('lock').onclick=()=>run(async()=>{try{await api('logout',{});}finally{lock();}});
byId('refresh').onclick=()=>run(async()=>{await refresh();byId('app').hidden=false;return 'Snapshot refreshed.';});
byId('search').oninput=byId('free').onchange=renderModels;
function nav() {
  for (const link of document.querySelectorAll('nav a')) {
    if (link.hash===(location.hash||'#providers')) link.setAttribute('aria-current','location');
    else link.removeAttribute('aria-current');
  }
}
window.addEventListener('hashchange',nav);
window.addEventListener('pagehide',lock);
nav();
