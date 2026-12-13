window.Orbit = window.Orbit || {};

window.Orbit.App = (function () {
  var Store = window.Orbit.Store;
  var Shell = window.Orbit.Shell;
  var C = window.Orbit.Components;
  var Core = window.Orbit.ViewsCore;
  var appEl = document.getElementById('app');
  var paletteEl = document.getElementById('palette-root');
  var lastPaletteOpener = null;

  function editorCursor(textarea) {
    var value = textarea.value.slice(0, textarea.selectionStart);
    var displayLine = value.split('\n').length;
    var visibleLines = (textarea.getAttribute('data-visible-lines') || '').split(',').filter(Boolean).map(Number);
    var line = visibleLines[displayLine - 1] || displayLine;
    var column = value.length - value.lastIndexOf('\n');
    return { line: line, column: column, selectionLength: Math.abs(textarea.selectionEnd - textarea.selectionStart), scrollTop: textarea.scrollTop, scrollLeft: textarea.scrollLeft };
  }

  function editorPositionForLine(source, line, column) {
    var lines = String(source || '').split('\n');
    var position = 0;
    for (var i = 0; i < Math.min(lines.length, Math.max(0, line - 1)); i += 1) position += lines[i].length + 1;
    return Math.min(String(source || '').length, position + Math.max(0, Math.min(Number(column || 1) - 1, (lines[Math.max(0, line - 1)] || '').length)));
  }

  function sourceForEditorInput(textarea, state, file) {
    var folds = state.editorFolds[file.id] || [];
    if (!folds.length) return textarea.value;
    var projection = Core.renderEditorProjection(state, file.id, file.content, { line: 1, column: 1 });
    var visible = textarea.value.split('\n');
    if (visible.length !== projection.visibleLineMap.length) {
      state.editorFolds[file.id] = [];
      return textarea.value;
    }
    var source = file.content.split('\n');
    projection.visibleLineMap.forEach(function (sourceLine, index) { source[sourceLine - 1] = visible[index]; });
    return source.join('\n');
  }

  function renderEditorProjection(textarea) {
    if (!textarea) return;
    var st = Store.getState();
    var file = Store.getFile(textarea.getAttribute('data-file-id'));
    if (!file) return;
    var cursor = editorCursor(textarea);
    var projection = Core.renderEditorProjection(st, file.id, file.content, cursor);
    textarea.setAttribute('data-visible-lines', projection.visibleLineMap.join(','));
    var hiddenRange = projection.ranges.filter(function (range) {
      return range.start < cursor.line && cursor.line <= range.end && (st.editorFolds[file.id] || []).indexOf(range.start) !== -1;
    }).sort(function (a, b) { return b.start - a.start || a.end - b.end; })[0];
    if (hiddenRange) {
      var displayLine = projection.visibleLineMap.indexOf(hiddenRange.start) + 1;
      var safePosition = editorPositionForLine(textarea.value, displayLine, 1);
      try { textarea.setSelectionRange(safePosition, safePosition); } catch (e) {}
      cursor = editorCursor(textarea);
    }
    if (textarea.value !== projection.editableContent) {
      textarea.value = projection.editableContent;
      var displayCursorLine = projection.visibleLineMap.indexOf(cursor.line) + 1;
      if (displayCursorLine < 1) displayCursorLine = projection.visibleLineMap.length;
      try { textarea.setSelectionRange(editorPositionForLine(textarea.value, displayCursorLine, cursor.column), editorPositionForLine(textarea.value, displayCursorLine, cursor.column)); } catch (e) {}
      cursor = editorCursor(textarea);
    }
    Store.setEditorCursor(file.id, cursor);
    var gutter = appEl.querySelector('.editor-gutter');
    var highlight = appEl.querySelector('.editor-highlight');
    if (gutter) gutter.innerHTML = projection.gutter;
    if (highlight) highlight.innerHTML = projection.code;
    appEl.querySelectorAll('.editor-gutter-row, .editor-code-line').forEach(function (row) {
      row.classList.toggle('is-active', Number(row.getAttribute('data-line')) === cursor.line && !!st.settings.editorActiveLine);
    });
    var status = appEl.querySelector('.editor-status-bar');
    if (status) status.firstElementChild.textContent = 'Ln ' + cursor.line + ', Col ' + cursor.column + (cursor.selectionLength ? ' · ' + cursor.selectionLength + ' selected' : '');
    return projection;
  }

  function syncEditorPresentation(textarea) {
    return renderEditorProjection(textarea);
  }

  function restoreEditorView() {
    var textarea = appEl.querySelector('.editor-textarea');
    if (!textarea) return;
    var state = Store.getState();
    var file = Store.getFile(textarea.getAttribute('data-file-id'));
    var initialProjection = file ? Core.renderEditorProjection(state, file.id, file.content, state.editorCursors[file.id] || { line: 1, column: 1 }) : null;
    if (initialProjection) {
      textarea.value = initialProjection.editableContent;
      textarea.setAttribute('data-visible-lines', initialProjection.visibleLineMap.join(','));
    }
    var saved = state.editorCursors[textarea.getAttribute('data-file-id')];
    if (saved) {
      textarea.scrollTop = saved.scrollTop || 0;
      textarea.scrollLeft = saved.scrollLeft || 0;
      var position = 0;
      var lines = textarea.value.split('\n');
      var visibleLines = (textarea.getAttribute('data-visible-lines') || '').split(',').filter(Boolean).map(Number);
      var displayLine = visibleLines.indexOf(saved.line) + 1;
      if (displayLine < 1) displayLine = visibleLines.findIndex(function (line) { return line > saved.line; }) + 1 || visibleLines.length || saved.line;
      for (var i = 0; i < Math.min(lines.length, displayLine - 1); i += 1) position += lines[i].length + 1;
      position = Math.min(textarea.value.length, position + Math.max(0, saved.column - 1));
      try { textarea.setSelectionRange(position, position + Math.min(saved.selectionLength || 0, textarea.value.length - position)); } catch (e) {}
    }
    syncEditorPresentation(textarea);
  }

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
    restoreEditorView();
  }

  function openPalette() {
    var st = Store.getState();
    if (!st.paletteOpen) {
      lastPaletteOpener = document.activeElement;
      st.paletteOpen = true;
      st.paletteMode = 'commands';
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

    if (action === 'review-changes') { Store.setView('review'); return; }
    if (action === 'agent-stop') { Store.requestCancellation(); return; }

    if (action === 'nav') Store.setView(el.getAttribute('data-view'));
    else if (action === 'open-palette') openPalette();
    else if (action === 'close-palette-backdrop' && e.target === el) closePalette();
    else if (action === 'run-palette-cmd') {
      var cmdId = el.getAttribute('data-cmd-id');
      var paletteCommands = st.paletteMode === 'files' ? st.files.filter(function (file) { return file.type === 'file'; }).map(function (file) { return { id: 'quick-open-' + file.id, run: function () { Store.openFileTab(file.id); } }; }) : Shell.getCommands(st);
      var cmd = paletteCommands.find(function (c) { return c.id === cmdId; });
      closePalette();
      if (cmd) cmd.run();
    } else if (action === 'toggle-sidebar') Store.setLayout({ sidebarOpen: !st.layout.sidebarOpen });
    else if (action === 'toggle-bottom') Store.setLayout({ bottomOpen: !st.layout.bottomOpen });
    else if (action === 'toggle-agent') Store.setLayout({ agentOpen: !st.layout.agentOpen });
    else if (action === 'toggle-folder') Store.toggleFolder(id);
    else if (action === 'open-file' || action === 'switch-tab') Store.openFileTab(id);
    else if (action === 'close-tab') {
      var closingFile = Store.getFile(id);
      if (closingFile && closingFile.dirty && !window.confirm('Discard unsaved synthetic changes to ' + closingFile.name + '?')) return;
      Store.closeFileTab(id);
    }
    else if (action === 'new-file') Store.beginExplorerInput('file');
    else if (action === 'new-folder') Store.beginExplorerInput('folder');
    else if (action === 'refresh-files') Store.showToast('Explorer refreshed (Synthetic FS).', 'info');
    else if (action === 'collapse-folders') { st.expandedFolders = []; Store.notify('explorer'); }
    else if (action === 'explorer-commit') { var explorerInput = document.querySelector('.explorer-inline-input'); Store.commitExplorerInput(explorerInput ? explorerInput.value : ''); }
    else if (action === 'explorer-cancel') Store.clearExplorerTransient();
    else if (action === 'context-open') { var contextItem = Store.getFile(id); if (contextItem && contextItem.type === 'folder') Store.toggleFolder(id); else Store.openFileTab(id); Store.clearExplorerTransient(); }
    else if (action === 'context-rename') Store.beginExplorerInput('rename', id);
    else if (action === 'context-delete') { if (window.confirm('Delete synthetic ' + id + '?')) Store.deleteSyntheticEntry(id); }
    else if (action === 'context-copy-path') { var copyItem = Store.getFile(id); Store.clearExplorerTransient(); Store.showToast('Copied synthetic path: ' + (copyItem ? copyItem.path : ''), 'info'); }
    else if (action === 'context-add-agent') Store.addFileToAgentContext(id);
    else if (action === 'save-file') Store.saveFile(id);
    else if (action === 'save-all') Store.saveAllFiles();
    else if (action === 'editor-undo') Store.undoFile(id);
    else if (action === 'editor-redo') Store.redoFile(id);
    else if (action === 'editor-fold') Store.toggleEditorFold(id, el.getAttribute('data-line'));
    else if (action === 'bottom-tab') { st.bottomTab = id; Store.notify('bottom'); }
    else if (action === 'term-tab') { st.activeTerminalTab = id; Store.notify('bottom'); }
    else if (action === 'open-project') Store.openProject(id);
    else if (action === 'open-project-modal') openProjectModal();
    else if (action === 'remove-project') { st.projects = st.projects.filter(function (p) { return p.id !== id; }); Store.notify('project'); }
    else if (action === 'restore-workspace') {
      if (!st.projects.length) st.projects = JSON.parse(JSON.stringify(window.Orbit.MockData.projects));
      Store.openProject(st.projects[0].id);
    } else if (action === 'switch-session') { st.activeSessionId = id; Store.notify('agent'); }
    else if (action === 'close-session') Store.closeAgentSession(id);
    else if (action === 'new-session') Store.addAgentSession('New Interactive Session', false);
    else if (action === 'agent-history-toggle') { var history = document.querySelector('.session-history'); if (history) history.open = !history.open; }
    else if (action === 'agent-mode') { st.agentMode = id; Store.notify('agent-mode'); }
    else if (action === 'agent-history') { st.activeSessionId = id; Store.notify('agent-history'); }
    else if (action === 'rename-session') {
      var currentSession = st.sessions.find(function (s) { return s.id === id; });
      var renamed = window.prompt('Rename session', currentSession ? currentSession.title : '');
      if (renamed) Store.renameAgentSession(id, renamed);
    }
    else if (action === 'agent-retry') Store.addAgentSession('Retry: ' + (st.sessions.find(function (s) { return s.id === st.activeSessionId; }) || {}).title, false);
    else if (action === 'agent-mention') Store.showToast('Synthetic context mention: chọn file/symbol trong prototype.', 'info');
    else if (action === 'agent-context-remove') Store.removeContextAttachment(el.getAttribute('data-path'));
    else if (action === 'agent-attach') Store.showToast('Synthetic attachment: không đọc filesystem trong prototype.', 'info');
    else if (action === 'review-changes') Store.showToast('Review Changes (Synthetic): chưa có commit hoặc push.', 'info');
    else if (action === 'undo-change') Store.showToast('Scoped Undo (Synthetic): chỉ mô phỏng thay đổi Agent, không chạm file thật.', 'warning');
    else if (action === 'undo-file') {
      if (el.getAttribute('data-origin') !== 'agent') Store.showToast('Undo blocked: pre-existing user modification must be preserved.', 'warning');
      else Store.showToast('Scoped file Undo (Synthetic): ' + el.getAttribute('data-path'), 'warning');
    }
    else if (action === 'review-open-agent') Store.setView('agent');
    else if (action === 'review-select-file') Store.setReviewState({ selectedPath: el.getAttribute('data-path') });
    else if (action === 'review-view-mode') Store.setReviewState({ viewMode: id });
    else if (action === 'review-stage-file') Store.toggleReviewStage(el.getAttribute('data-path'));
    else if (action === 'review-request-commit') Store.requestSyntheticCommit();
    else if (action === 'review-confirm-commit') Store.confirmSyntheticCommit();
    else if (action === 'review-cancel-commit') Store.setReviewState({ commitPending: false, lastAction: 'Synthetic commit cancelled' });
    else if (action === 'review-keep-file') Store.setReviewState({ lastAction: 'Synthetic keep changes: no staging or commit performed' });
    else if (action === 'review-undo-file') {
      if (el.getAttribute('data-origin') !== 'agent') Store.setReviewState({ lastAction: 'Undo blocked: pre-existing user modification preserved' });
      else Store.setReviewState({ lastAction: 'Synthetic scoped file undo: ' + el.getAttribute('data-path') });
    }
    else if (action === 'toggle-context-inspector') Store.toggleContextInspector();
    else if (action === 'toggle-permission-inspector') Store.togglePermissionInspector();
    else if (action === 'context-pin') Store.toggleContextAttachment(el.getAttribute('data-path'));
    else if (action === 'context-remove') Store.removeContextAttachment(el.getAttribute('data-path'));
    else if (action === 'approval-approve') Store.resolveSyntheticApproval('approved', st.permissionInspector.approvalId);
    else if (action === 'approval-deny') Store.resolveSyntheticApproval('denied', st.permissionInspector.approvalId);
    else if (action === 'agent-cancel') Store.requestCancellation();
    else if (action === 'agent-reconcile') Store.reconcileUnknownOutcome();
    else if (action === 'toggle-cli-preview') Store.toggleCliPreview();
    else if (action === 'cli-cancel') Store.submitCliPreview('/stop');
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
    if (e.target.getAttribute('data-action') === 'cli-submit') {
      e.preventDefault();
      var commandInput = e.target.querySelector('[name="cli-command"]');
      var command = commandInput ? commandInput.value : '';
      if (!command.trim()) return;
      Store.submitCliPreview(command);
      commandInput.value = '';
      return;
    }
    if (e.target.getAttribute('data-action') === 'agent-submit') {
      e.preventDefault();
      var ta = document.getElementById('agent-prompt-input');
      var txt = ta ? ta.value.trim() : '';
      if (!txt) return;
      var activeSessionId = Store.getState().activeSessionId;
      if (!Store.appendConversationMessage(activeSessionId, txt)) {
        Store.addAgentSession(txt, false);
      } else {
        Store.getState().layout.agentPromptDraft = '';
        Store.getState().layout.agentPromptDrafts[activeSessionId] = '';
        Store.notify('draft');
      }
    }
  });

  appEl.addEventListener('input', function (e) {
    var target = e.target;
    if (target.getAttribute('data-action') === 'editor-input') {
      var editorState = Store.getState();
      var editorFile = Store.getFile(target.getAttribute('data-file-id'));
      if (editorFile) Store.updateFileContent(editorFile.id, sourceForEditorInput(target, editorState, editorFile), true);
      syncEditorPresentation(target);
    } else if (target.getAttribute('data-action') === 'explorer-input') {
      var inputState = Store.getState().explorerInput;
      if (inputState) inputState.value = target.value;
    }
  });

  appEl.addEventListener('keydown', function (e) {
    var target = e.target;
    if (target.getAttribute('data-action') === 'editor-input' && e.key === 'Tab') {
      e.preventDefault();
      var start = target.selectionStart;
      var end = target.selectionEnd;
      var spaces = ' '.repeat(Number(Store.getState().settings.editorTabSize) || 4);
      target.setRangeText(spaces, start, end, 'end');
      var tabState = Store.getState();
      var tabFile = Store.getFile(target.getAttribute('data-file-id'));
      if (tabFile) Store.updateFileContent(tabFile.id, sourceForEditorInput(target, tabState, tabFile), true);
      syncEditorPresentation(target);
    } else if (target.getAttribute('data-action') === 'explorer-input' && e.key === 'Enter') {
      e.preventDefault();
      Store.commitExplorerInput(target.value);
    } else if (target.getAttribute('data-action') === 'explorer-input' && e.key === 'Escape') {
      e.preventDefault();
      Store.clearExplorerTransient();
    }
  });

  appEl.addEventListener('keyup', function (e) { if (e.target && e.target.getAttribute && e.target.getAttribute('data-action') === 'editor-input') syncEditorPresentation(e.target); });
  appEl.addEventListener('click', function (e) { if (e.target && e.target.getAttribute && e.target.getAttribute('data-action') === 'editor-input') syncEditorPresentation(e.target); });
  appEl.addEventListener('select', function (e) { if (e.target && e.target.getAttribute && e.target.getAttribute('data-action') === 'editor-input') syncEditorPresentation(e.target); });
  appEl.addEventListener('scroll', function (e) { if (e.target && e.target.getAttribute && e.target.getAttribute('data-action') === 'editor-input') syncEditorPresentation(e.target); }, true);

  appEl.addEventListener('contextmenu', function (e) {
    var item = e.target.closest('.tree-item');
    if (!item) return;
    e.preventDefault();
    var rect = appEl.getBoundingClientRect();
    Store.getState().explorerMenu = { id: item.getAttribute('data-id'), x: e.clientX - rect.left, y: e.clientY - rect.top };
    Store.notify('explorer-menu');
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
    else if (action === 'agent-mode-select') { st.agentMode = el.value; Store.notify('agent-mode'); }
    else if (action === 'setting-select') {
      var key = el.getAttribute('data-key');
      var raw = el.value;
      var parsed = (raw === 'true' || raw === 'false') ? (raw === 'true') : (!isNaN(Number(raw)) && raw !== '' ? Number(raw) : raw);
      Store.updateSetting(key, parsed);
    }
  });

  var activeResize = null;
  var lastResizeTap = null;

  function resizeDefault(kind) {
    if (kind === 'sidebar') return { sidebarWidth: 240 };
    if (kind === 'agent') return { agentWidth: 420 };
    return { bottomHeight: 190 };
  }

  function resizeLimits(kind) {
    var st = Store.getState();
    var body = document.querySelector('.workspace-body');
    var width = body ? body.clientWidth : window.innerWidth;
    var height = body ? body.clientHeight : window.innerHeight;
    if (kind === 'sidebar') {
      var sidebarMax = width - 48 - 10 - (st.layout.agentOpen ? st.layout.agentWidth + 5 : 0) - 260;
      return { min: 180, max: Math.max(180, Math.min(420, sidebarMax)) };
    }
    if (kind === 'agent') {
      var agentMax = width - 48 - 10 - (st.layout.sidebarOpen ? st.layout.sidebarWidth + 5 : 0) - 260;
      return { min: 260, max: Math.max(260, Math.min(640, agentMax)) };
    }
    var bottomMax = height - 120;
    return { min: 120, max: Math.max(120, Math.min(480, bottomMax)) };
  }

  function resizeValue(kind, startSize, startX, startY, ev) {
    var delta = kind === 'bottom' ? startY - ev.clientY : (kind === 'sidebar' ? ev.clientX - startX : startX - ev.clientX);
    var limits = resizeLimits(kind);
    return Math.max(limits.min, Math.min(limits.max, startSize + delta));
  }

  function resizePatch(kind, value) {
    if (kind === 'sidebar') return { sidebarWidth: value };
    if (kind === 'agent') return { agentWidth: value };
    return { bottomHeight: value };
  }

  function applyResizeVisual(kind, value) {
    var target = kind === 'sidebar' ? document.querySelector('.sidebar-panel') : (kind === 'agent' ? document.querySelector('.agent-panel') : document.querySelector('.bottom-panel'));
    if (!target) return;
    target.style[kind === 'bottom' ? 'height' : 'width'] = value + 'px';
  }

  function finishResize(cancelled) {
    if (!activeResize) return;
    var current = activeResize;
    activeResize = null;
    current.sep.classList.remove('is-dragging');
    document.documentElement.classList.remove('is-resizing');
    try { current.sep.releasePointerCapture(current.pointerId); } catch (e) {}
    current.sep.removeEventListener('pointermove', current.onMove);
    current.sep.removeEventListener('pointerup', current.onUp);
    current.sep.removeEventListener('pointercancel', current.onCancel);
    current.sep.removeEventListener('lostpointercapture', current.onCancel);
    if (!cancelled) {
      lastResizeTap = current.moved ? null : { kind: current.kind, at: Date.now(), x: current.startX, y: current.startY };
      Store.setLayout(resizePatch(current.kind, current.value));
    }
  }

  appEl.addEventListener('pointerdown', function (e) {
    var sep = e.target.closest('[data-resize]');
    if (!sep || (e.pointerType === 'mouse' && e.button !== 0)) return;
    var kind = sep.getAttribute('data-resize');
    if (lastResizeTap && lastResizeTap.kind === kind && Date.now() - lastResizeTap.at < 450 && Math.abs(e.clientX - lastResizeTap.x) <= 4 && Math.abs(e.clientY - lastResizeTap.y) <= 4) {
      lastResizeTap = null;
      Store.setLayout(resizeDefault(kind));
      return;
    }
    var st = Store.getState();
    var startSize = kind === 'sidebar' ? st.layout.sidebarWidth : (kind === 'agent' ? st.layout.agentWidth : st.layout.bottomHeight);
    activeResize = { sep: sep, kind: kind, pointerId: e.pointerId, startX: e.clientX, startY: e.clientY, startSize: startSize, value: startSize, moved: false };
    sep.classList.add('is-dragging');
    document.documentElement.classList.add('is-resizing');
    try { sep.setPointerCapture(e.pointerId); } catch (err) {}
    activeResize.onMove = function (ev) {
      if (!activeResize || ev.pointerId !== activeResize.pointerId) return;
      if (Math.abs(ev.clientX - activeResize.startX) > 3 || Math.abs(ev.clientY - activeResize.startY) > 3) activeResize.moved = true;
      activeResize.value = resizeValue(kind, startSize, e.clientX, e.clientY, ev);
      applyResizeVisual(kind, activeResize.value);
    };
    activeResize.onUp = function (ev) {
      if (ev.pointerId === activeResize.pointerId) finishResize(false);
    };
    activeResize.onCancel = function (ev) {
      if (!activeResize || ev.pointerId === activeResize.pointerId) finishResize(true);
    };
    sep.addEventListener('pointermove', activeResize.onMove);
    sep.addEventListener('pointerup', activeResize.onUp);
    sep.addEventListener('pointercancel', activeResize.onCancel);
    sep.addEventListener('lostpointercapture', activeResize.onCancel);
  });

  function clampLayoutToViewport() {
    if (activeResize) return;
    var st = Store.getState();
    var patch = {};
    ['sidebar', 'agent', 'bottom'].forEach(function (kind) {
      var key = kind === 'sidebar' ? 'sidebarWidth' : (kind === 'agent' ? 'agentWidth' : 'bottomHeight');
      var limits = resizeLimits(kind);
      var value = Math.max(limits.min, Math.min(limits.max, st.layout[key]));
      if (value !== st.layout[key]) patch[key] = value;
    });
    if (Object.keys(patch).length) Store.setLayout(patch);
  }

  window.addEventListener('resize', clampLayoutToViewport);

  document.addEventListener('keydown', function (e) {
    var st = Store.getState();
    var target = e.target;
    var isTextInput = target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable);
    var isEditorInput = target && target.getAttribute && target.getAttribute('data-action') === 'editor-input';
    if (isTextInput && !isEditorInput && !st.paletteOpen && !(e.ctrlKey && ['s', 'z', 'y'].indexOf(e.key.toLowerCase()) !== -1)) return;

    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'p') {
      e.preventDefault();
      if (st.paletteOpen) closePalette(); else Store.openQuickOpen();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
      e.preventDefault();
      if (e.shiftKey) {
        var saveAsFile = Store.getFile(st.activeTabId);
        if (saveAsFile) Store.showToast('Save As (Synthetic): ' + saveAsFile.path, 'info');
      } else Store.saveFile(st.activeTabId);
      return;
    }
    if (isEditorInput && (e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') {
      e.preventDefault();
      Store.undoFile(st.activeTabId);
      return;
    }
    if (isEditorInput && (e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'y') {
      e.preventDefault();
      Store.redoFile(st.activeTabId);
      return;
    }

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
      var cmds = st.paletteMode === 'files' ? st.files.filter(function (file) { return file.type === 'file'; }).map(function (file) { return { id: 'quick-open-' + file.id, label: file.path, run: function () { Store.openFileTab(file.id); } }; }) : Shell.getCommands(st);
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
        var sidebarLimits = resizeLimits('sidebar');
        Store.setLayout({ sidebarWidth: Math.max(sidebarLimits.min, Math.min(sidebarLimits.max, st.layout.sidebarWidth + (e.key === 'ArrowRight' ? 16 : -16))) });
      } else if (rk === 'agent' && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) {
        e.preventDefault();
        var agentLimits = resizeLimits('agent');
        Store.setLayout({ agentWidth: Math.max(agentLimits.min, Math.min(agentLimits.max, st.layout.agentWidth + (e.key === 'ArrowLeft' ? 16 : -16))) });
      } else if (rk === 'bottom' && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
        e.preventDefault();
        var bottomLimits = resizeLimits('bottom');
        Store.setLayout({ bottomHeight: Math.max(bottomLimits.min, Math.min(bottomLimits.max, st.layout.bottomHeight + (e.key === 'ArrowUp' ? 16 : -16))) });
      }
    }
  });

  Store.subscribe(function (state, reason) {
    render();
    if (state.paletteOpen && reason === 'palette') renderPaletteOnly();
  });
  render();
})();
