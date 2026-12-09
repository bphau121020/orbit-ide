window.Orbit = window.Orbit || {};

window.Orbit.App = (function () {
  var Store = window.Orbit.Store;
  var Shell = window.Orbit.Shell;
  var C = window.Orbit.Components;
  var appEl = document.getElementById('app');
  var paletteEl = document.getElementById('palette-root');
  var lastPaletteOpener = null;

  function renderPaletteOnly() {
    var st = Store.getState();
    paletteEl.innerHTML = Shell.renderPalette(st);
    var inp = document.getElementById('palette-search-input');
    if (inp) {
      inp.focus();
      var len = inp.value.length;
      try { inp.setSelectionRange(len, len); } catch (e) {}
    }
  }

  function render() {
    var active = document.activeElement;
    var focusId = active && active.getAttribute ? active.getAttribute('data-focus-id') : null;
    var selStart = active && typeof active.selectionStart === 'number' ? active.selectionStart : null;
    var selEnd = active && typeof active.selectionEnd === 'number' ? active.selectionEnd : null;

    appEl.innerHTML = Shell.renderShell(Store.getState());

    if (focusId && focusId !== 'palette-search-input') {
      var target = appEl.querySelector('[data-focus-id="' + focusId + '"]');
      if (target) {
        target.focus();
        if (selStart !== null && typeof target.setSelectionRange === 'function') {
          try { target.setSelectionRange(selStart, selEnd); } catch (e) {}
        }
      }
    }
  }

  function openPalette() {
    var st = Store.getState();
    if (!st.paletteOpen) {
      lastPaletteOpener = document.activeElement;
      st.paletteOpen = true;
      st.paletteQuery = '';
      st.paletteIndex = 0;
      renderPaletteOnly();
    }
  }

  function closePalette() {
    var st = Store.getState();
    if (st.paletteOpen) {
      st.paletteOpen = false;
      paletteEl.innerHTML = '';
      if (lastPaletteOpener && document.contains(lastPaletteOpener) && typeof lastPaletteOpener.focus === 'function') {
        lastPaletteOpener.focus();
      }
    }
  }

  function openCreateTaskModal(existingTask) {
    var st = Store.getState();
    var isEdit = !!existingTask;
    var depChecks = st.tasks.filter(function (t) { return !existingTask || t.id !== existingTask.id; }).map(function (t) {
      var chk = existingTask && existingTask.dependencies.indexOf(t.id) !== -1;
      return '<label style="display:flex;align-items:center;gap:6px"><input type="checkbox" class="task-dep-chk" value="' + C.esc(t.id) + '"' + (chk ? ' checked' : '') + '><span>' + C.esc(t.id + ' — ' + t.title) + '</span></label>';
    }).join('');

    C.openModal({
      title: isEdit ? 'Chỉnh sửa Task ' + existingTask.id : 'Tạo Task mới',
      body:
        '<label style="display:flex;flex-direction:column;gap:4px"><span>Tiêu đề</span><input id="m-task-title" class="input" value="' + C.esc(isEdit ? existingTask.title : '') + '"></label>' +
        '<div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">' +
          '<label style="display:flex;flex-direction:column;gap:4px"><span>Priority</span><select id="m-task-prio" class="select">' +
            ['P0', 'P1', 'P2', 'P3'].map(function (p) { return '<option value="' + p + '"' + (isEdit && existingTask.priority === p ? ' selected' : '') + '>' + p + '</option>'; }).join('') +
          '</select></label>' +
          '<label style="display:flex;flex-direction:column;gap:4px"><span>Trạng thái ban đầu</span><select id="m-task-state" class="select">' +
            ['Queued', 'Backlog'].map(function (s) { return '<option value="' + s + '"' + (isEdit && existingTask.state === s ? ' selected' : '') + '>' + s + '</option>'; }).join('') +
          '</select></label>' +
        '</div>' +
        '<label style="display:flex;flex-direction:column;gap:4px"><span>Mô tả</span><textarea id="m-task-desc" class="input" style="height:64px;padding:6px">' + C.esc(isEdit ? existingTask.description : '') + '</textarea></label>' +
        '<div><div style="margin-bottom:4px">Dependencies</div><div style="max-height:110px;overflow-y:auto;display:flex;flex-direction:column;gap:4px">' + depChecks + '</div></div>',
      footer:
        '<button type="button" class="btn" data-modal-close="1">Hủy</button>' +
        '<button type="button" class="btn btn-primary" id="m-task-save">Lưu Task</button>',
      onMount: function (dialog, close) {
        dialog.querySelector('#m-task-save').addEventListener('click', function () {
          var title = dialog.querySelector('#m-task-title').value.trim();
          if (!title) return;
          var prio = dialog.querySelector('#m-task-prio').value;
          var stateVal = dialog.querySelector('#m-task-state').value;
          var desc = dialog.querySelector('#m-task-desc').value.trim();
          var deps = [];
          dialog.querySelectorAll('.task-dep-chk:checked').forEach(function (cb) { deps.push(cb.value); });
          if (isEdit) {
            var ok = Store.updateTask(existingTask.id, { title: title, priority: prio, description: desc, dependencies: deps });
            if (!ok) return;
          } else {
            Store.createTask({ title: title, priority: prio, state: stateVal, description: desc, dependencies: deps });
          }
          close();
        });
      }
    });
  }

  function openAddProviderModal() {
    C.openModal({
      title: 'Thêm Provider mô phỏng',
      body:
        '<label style="display:flex;flex-direction:column;gap:4px"><span>Tên Provider</span><input id="m-prov-name" class="input" placeholder="Ví dụ: Local LlamaCpp"></label>' +
        '<label style="display:flex;flex-direction:column;gap:4px"><span>Endpoint</span><input id="m-prov-url" class="input mono" value="http://127.0.0.1:8080/v1"></label>',
      footer:
        '<button type="button" class="btn" data-modal-close="1">Hủy</button>' +
        '<button type="button" class="btn btn-primary" id="m-prov-save">Thêm</button>',
      onMount: function (dialog, close) {
        dialog.querySelector('#m-prov-save').addEventListener('click', function () {
          var name = dialog.querySelector('#m-prov-name').value.trim();
          var url = dialog.querySelector('#m-prov-url').value.trim();
          if (!name || !url) return;
          Store.addProvider({ name: name, endpoint: url });
          close();
        });
      }
    });
  }

  function openProjectModal() {
    C.openModal({
      title: 'Mở thư mục dự án (Mô phỏng)',
      body:
        '<label style="display:flex;flex-direction:column;gap:4px"><span>Tên Workspace</span><input id="m-proj-name" class="input" value="orbit_plugins"></label>' +
        '<label style="display:flex;flex-direction:column;gap:4px"><span>Đường dẫn cục bộ</span><input id="m-proj-path" class="input mono" value="D:\\projects\\orbit_plugins"></label>',
      footer:
        '<button type="button" class="btn" data-modal-close="1">Hủy</button>' +
        '<button type="button" class="btn btn-primary" id="m-proj-open">Mở Workspace</button>',
      onMount: function (dialog, close) {
        dialog.querySelector('#m-proj-open').addEventListener('click', function () {
          var st = Store.getState();
          var name = dialog.querySelector('#m-proj-name').value.trim();
          var path = dialog.querySelector('#m-proj-path').value.trim();
          if (!name || !path) return;
          var id = 'proj-' + Date.now();
          st.projects.unshift({ id: id, name: name, path: path, branch: 'main', lastOpened: 'Vừa xong', status: 'Ready' });
          Store.openProject(id);
          close();
        });
      }
    });
  }

  appEl.addEventListener('click', function (e) {
    var el = e.target.closest('[data-action], [role="switch"]');
    if (!el) return;
    var st = Store.getState();

    if (el.getAttribute('role') === 'switch') {
      if (el.id === 'prov-enable-switch') {
        Store.toggleProvider(st.selectedProviderId);
        return;
      }
      if (el.id.indexOf('sk-toggle-') === 0) {
        var skId = el.id.replace('sk-toggle-', '');
        var sk = st.skillsAndMcp.find(function (x) { return x.id === skId; });
        if (sk && sk.status !== 'Unavailable') {
          sk.enabled = !sk.enabled;
          if (sk.kind === 'MCP') sk.mcpState = sk.enabled ? (sk.onDemand ? 'Lazy (On-demand)' : 'Connected') : 'Disconnected';
          Store.notify('skills');
        }
        return;
      }
      if (el.id.indexOf('set-') === 0) {
        var key = el.id.replace('set-', '');
        Store.updateSetting(key, !st.settings[key]);
        return;
      }
    }

    var action = el.getAttribute('data-action');
    var id = el.getAttribute('data-id');

    if (action === 'nav') Store.setView(el.getAttribute('data-view'));
    else if (action === 'open-palette') openPalette();
    else if (action === 'close-palette-backdrop' && e.target === el) closePalette();
    else if (action === 'run-palette-cmd') {
      var cmdId = el.getAttribute('data-cmd-id');
      var cmd = Shell.getCommands(st).find(function (c) { return c.id === cmdId; });
      closePalette();
      if (cmd) cmd.run();
    } else if (action === 'toggle-sidebar') Store.setLayout({ sidebarOpen: !st.layout.sidebarOpen });
    else if (action === 'toggle-bottom') Store.setLayout({ bottomOpen: !st.layout.bottomOpen });
    else if (action === 'toggle-agent') Store.setLayout({ agentOpen: !st.layout.agentOpen });
    else if (action === 'toggle-folder') Store.toggleFolder(id);
    else if (action === 'open-file' || action === 'switch-tab') Store.openFileTab(id);
    else if (action === 'close-tab') Store.closeFileTab(id);
    else if (action === 'bottom-tab') { st.bottomTab = id; Store.notify('bottom'); }
    else if (action === 'term-tab') { st.activeTerminalTab = id; Store.notify('bottom'); }
    else if (action === 'open-project') Store.openProject(id);
    else if (action === 'open-project-modal') openProjectModal();
    else if (action === 'remove-project') { st.projects = st.projects.filter(function (p) { return p.id !== id; }); Store.notify('project'); }
    else if (action === 'restore-workspace') {
      if (!st.projects.length) st.projects = JSON.parse(JSON.stringify(window.Orbit.MockData.projects));
      Store.openProject(st.projects[0].id);
    } else if (action === 'switch-session') { st.activeSessionId = id; Store.notify('agent'); }
    else if (action === 'new-session') Store.addAgentSession('New Interactive Session', false);
    else if (action === 'toggle-step-collapse') Store.toggleStepCollapse(st.activeSessionId, el.getAttribute('data-step'), el.getAttribute('data-field'));
    else if (action === 'agent-pause') Store.setSessionState(st.activeSessionId, 'Paused');
    else if (action === 'agent-resume') Store.setSessionState(st.activeSessionId, 'Running tools');
    else if (action === 'agent-stop') Store.setSessionState(st.activeSessionId, 'Failed');
    else if (action === 'agent-restore-ckpt') Store.setSessionState(st.activeSessionId, 'Restoring checkpoint');
    else if (action === 'agent-approve') Store.setSessionState(st.activeSessionId, 'Completed');
    else if (action === 'agent-reject') Store.setSessionState(st.activeSessionId, 'Paused');
    else if (action === 'agent-add-queue') {
      var ta = document.getElementById('agent-prompt-input');
      var txt = ta ? ta.value.trim() : '';
      if (!txt) { Store.showToast('Nhập prompt trước khi thêm vào queue.', 'warning'); return; }
      Store.addAgentSession(txt, true);
    } else if (action === 'run-failover') Store.runFailoverScenario();
    else if (action === 'set-routing-mode') Store.setRoutingMode(id);
    else if (action === 'auto-select-model') Store.setRoutingMode(st.settings.routingMode);
    else if (action === 'select-model') Store.selectModel(id, true);
    else if (action === 'toggle-zero-cost') Store.toggleZeroCostLock();
    else if (action === 'refresh-ranking') {
      st.models.forEach(function (m) { if (m.trust !== 'unknown') m.updatedAt = '2026-12-08'; });
      Store.showToast('Đã làm mới bảng xếp hạng coding benchmark (Mock).', 'success');
    } else if (action === 'reset-model-filter') {
      st.modelFilter = { query: '', provider: 'all', freeOnly: false, sortBy: 'codingScore', sortDir: 'desc' };
      Store.notify('models');
    } else if (action === 'task-view-mode') { st.taskViewMode = id; Store.notify('tasks'); }
    else if (action === 'toggle-queue-pause') Store.toggleQueuePaused();
    else if (action === 'select-task') { st.selectedTaskId = el.getAttribute('data-task-id'); Store.notify('tasks'); }
    else if (action === 'task-act') Store.taskAction(id, el.getAttribute('data-act'));
    else if (action === 'task-reorder') Store.reorderQueuedTask(id, Number(el.getAttribute('data-dir')));
    else if (action === 'create-task-modal') openCreateTaskModal(null);
    else if (action === 'edit-task-modal') openCreateTaskModal(st.tasks.find(function (t) { return t.id === id; }));
    else if (action === 'select-provider') { st.selectedProviderId = id; Store.notify('provider'); }
    else if (action === 'add-provider-modal') openAddProviderModal();
    else if (action === 'save-provider-mask') {
      var inpCred = document.getElementById('prov-cred');
      var val = inpCred ? inpCred.value.trim() : '';
      if (val) {
        var suffix = val.slice(-4);
        Store.updateProvider(id, { credentialMask: '••••' + suffix, hasCredential: true });
        Store.showToast('Đã lưu credential mask (không lưu secret thật).', 'success');
      }
    } else if (action === 'test-provider') {
      var provObj = Store.getProvider(id);
      var ep = provObj ? provObj.endpoint.trim() : '';
      var isInvalidEp = !ep || (!/^https?:\/\//i.test(ep)) || /(error|fail|invalid)/i.test(ep);
      if (isInvalidEp) {
        Store.updateProvider(id, { status: 'Error' });
        Store.showToast('Test Connection (Mock): Kết nối thất bại tới ' + (provObj ? provObj.name : id), 'error');
      } else {
        Store.updateProvider(id, { status: 'Connected' });
        Store.showToast('Test Connection (Mock): Kết nối thành công tới ' + (provObj ? provObj.name : id), 'success');
      }
    } else if (action === 'select-skill') { st.selectedSkillId = id; Store.notify('skills'); }
    else if (action === 'settings-cat') { st.settingsCategory = id; Store.notify('settings'); }
    else if (action === 'settings-clear-search') { st.settingsQuery = ''; Store.notify('settings'); }
    else if (action === 'restore-settings') Store.restoreDefaultSettings();
    else if (action === 'reset-prototype') Store.resetPrototypeData();
  });

  appEl.addEventListener('submit', function (e) {
    if (e.target.getAttribute('data-action') === 'agent-submit') {
      e.preventDefault();
      var ta = document.getElementById('agent-prompt-input');
      var txt = ta ? ta.value.trim() : '';
      if (!txt) return;
      Store.addAgentSession(txt, false);
    }
  });

  paletteEl.addEventListener('click', function (e) {
    var st = Store.getState();
    if (e.target.getAttribute('data-action') === 'close-palette-backdrop') {
      closePalette();
      return;
    }
    var btn = e.target.closest('[data-action="run-palette-cmd"]');
    if (btn) {
      var cmdId = btn.getAttribute('data-cmd-id');
      var cmd = Shell.getCommands(st).find(function (c) { return c.id === cmdId; });
      closePalette();
      if (cmd) cmd.run();
    }
  });

  paletteEl.addEventListener('input', function (e) {
    if (e.target.getAttribute('data-action') === 'palette-input') {
      var st = Store.getState();
      st.paletteQuery = e.target.value;
      st.paletteIndex = 0;
      renderPaletteOnly();
    }
  });

  appEl.addEventListener('input', function (e) {
    var el = e.target;
    var action = el.getAttribute('data-action');
    var st = Store.getState();
    if (action === 'model-search') { st.modelFilter.query = el.value; Store.notify('models'); }
    else if (action === 'settings-search') { st.settingsQuery = el.value; Store.notify('settings'); }
    else if (action === 'provider-endpoint') { Store.updateProvider(el.getAttribute('data-id'), { endpoint: el.value }); }
  });

  appEl.addEventListener('change', function (e) {
    var el = e.target;
    var action = el.getAttribute('data-action');
    var st = Store.getState();
    if (action === 'model-filter-provider') { st.modelFilter.provider = el.value; Store.notify('models'); }
    else if (action === 'model-free-only') { st.modelFilter.freeOnly = el.checked; Store.notify('models'); }
    else if (action === 'model-sort') { st.modelFilter.sortBy = el.value; Store.notify('models'); }
    else if (action === 'agent-model-select') Store.selectModel(el.value, true);
    else if (action === 'agent-state-sim') Store.setSessionState(st.activeSessionId, el.value);
    else if (action === 'setting-select') {
      var key = el.getAttribute('data-key');
      var raw = el.value;
      var parsed = (raw === 'true' || raw === 'false') ? (raw === 'true') : (!isNaN(Number(raw)) && raw !== '' ? Number(raw) : raw);
      Store.updateSetting(key, parsed);
    }
  });

  appEl.addEventListener('dblclick', function (e) {
    var sep = e.target.closest('[data-resize]');
    if (!sep) return;
    var kind = sep.getAttribute('data-resize');
    if (kind === 'sidebar') Store.setLayout({ sidebarWidth: 240 });
    else if (kind === 'agent') Store.setLayout({ agentWidth: 360 });
    else if (kind === 'bottom') Store.setLayout({ bottomHeight: 200 });
  });

  appEl.addEventListener('mousedown', function (e) {
    var sep = e.target.closest('[data-resize]');
    if (!sep) return;
    e.preventDefault();
    var kind = sep.getAttribute('data-resize');
    sep.classList.add('is-dragging');
    var startX = e.clientX;
    var startY = e.clientY;
    var st = Store.getState();
    var startSize = kind === 'sidebar' ? st.layout.sidebarWidth : (kind === 'agent' ? st.layout.agentWidth : st.layout.bottomHeight);

    function onMove(ev) {
      if (kind === 'sidebar') {
        var nw = Math.max(180, Math.min(420, startSize + (ev.clientX - startX)));
        Store.setLayout({ sidebarWidth: nw });
      } else if (kind === 'agent') {
        var aw = Math.max(280, Math.min(640, startSize - (ev.clientX - startX)));
        Store.setLayout({ agentWidth: aw });
      } else if (kind === 'bottom') {
        var bh = Math.max(120, Math.min(480, startSize - (ev.clientY - startY)));
        Store.setLayout({ bottomHeight: bh });
      }
    }

    function onUp() {
      sep.classList.remove('is-dragging');
      document.removeEventListener('mousemove', onMove);
      document.removeEventListener('mouseup', onUp);
    }

    document.addEventListener('mousemove', onMove);
    document.addEventListener('mouseup', onUp);
  });

  document.addEventListener('keydown', function (e) {
    var st = Store.getState();

    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      if (st.paletteOpen) closePalette(); else openPalette();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === 'p') {
      e.preventDefault();
      if (st.paletteOpen) closePalette(); else openPalette();
      return;
    }

    if (st.paletteOpen) {
      var cmds = Shell.getCommands(st);
      var q = st.paletteQuery.trim().toLowerCase();
      var filtered = q ? cmds.filter(function (c) { return c.label.toLowerCase().indexOf(q) !== -1; }) : cmds;
      if (e.key === 'Escape') {
        e.preventDefault();
        closePalette();
      } else if (e.key === 'ArrowDown') {
        e.preventDefault();
        st.paletteIndex = Math.min(filtered.length - 1, st.paletteIndex + 1);
        renderPaletteOnly();
      } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        st.paletteIndex = Math.max(0, st.paletteIndex - 1);
        renderPaletteOnly();
      } else if (e.key === 'Enter') {
        e.preventDefault();
        var item = filtered[st.paletteIndex];
        closePalette();
        if (item) item.run();
      }
      return;
    }

    if (e.key === 'Escape' && st.toast) {
      Store.clearToast();
      return;
    }

    if (e.ctrlKey && e.key.toLowerCase() === 'b') {
      e.preventDefault();
      Store.setLayout({ sidebarOpen: !st.layout.sidebarOpen });
    } else if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === 'a') {
      e.preventDefault();
      Store.setLayout({ agentOpen: !st.layout.agentOpen });
    } else if (e.ctrlKey && e.key === '`') {
      e.preventDefault();
      Store.setLayout({ bottomOpen: !st.layout.bottomOpen });
    } else if (e.ctrlKey && e.key.toLowerCase() === 'o') {
      e.preventDefault();
      Store.setView('welcome');
    } else if (e.ctrlKey && e.key === ',') {
      e.preventDefault();
      Store.setView('settings');
    } else if (e.key === 'F6') {
      e.preventDefault();
      var landmarks = Array.prototype.slice.call(appEl.querySelectorAll('header, nav, aside:not(.is-collapsed), main, footer'));
      if (!landmarks.length) return;
      var curIdx = landmarks.findIndex(function (l) { return l.contains(document.activeElement); });
      var nextIdx = e.shiftKey ? (curIdx - 1 + landmarks.length) % landmarks.length : (curIdx + 1) % landmarks.length;
      var focusTarget = landmarks[nextIdx].querySelector('button, input, select, [tabindex]') || landmarks[nextIdx];
      if (focusTarget && typeof focusTarget.focus === 'function') focusTarget.focus();
    } else if (e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
      var focusedTask = document.activeElement && document.activeElement.getAttribute ? document.activeElement.getAttribute('data-task-id') : null;
      if (focusedTask) {
        e.preventDefault();
        Store.reorderQueuedTask(focusedTask, e.key === 'ArrowUp' ? -1 : 1);
      }
    } else if (document.activeElement && document.activeElement.getAttribute && document.activeElement.getAttribute('data-resize')) {
      var rk = document.activeElement.getAttribute('data-resize');
      if (rk === 'sidebar' && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) {
        e.preventDefault();
        Store.setLayout({ sidebarWidth: Math.max(180, Math.min(420, st.layout.sidebarWidth + (e.key === 'ArrowRight' ? 16 : -16))) });
      } else if (rk === 'agent' && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) {
        e.preventDefault();
        Store.setLayout({ agentWidth: Math.max(280, Math.min(640, st.layout.agentWidth + (e.key === 'ArrowLeft' ? 16 : -16))) });
      } else if (rk === 'bottom' && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
        e.preventDefault();
        Store.setLayout({ bottomHeight: Math.max(120, Math.min(480, st.layout.bottomHeight + (e.key === 'ArrowUp' ? 16 : -16))) });
      }
    }
  });

  Store.subscribe(render);
  render();
})();
