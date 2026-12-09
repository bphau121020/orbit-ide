window.Orbit = window.Orbit || {};

window.Orbit.ViewsCore = (function () {
  var Icons = window.Orbit.Icons;
  var C = window.Orbit.Components;
  var Store = window.Orbit.Store;

  function renderWelcome(state) {
    var readyProviders = state.providers.filter(function (p) { return p.enabled && p.status !== 'Error'; }).length;
    var projectRows = state.projects.length
      ? state.projects.map(function (proj) {
          var isMissing = proj.status === 'Missing';
          return (
            '<div class="project-row">' +
              '<div style="min-width:0;flex:1">' +
                '<div style="display:flex;align-items:center;gap:8px;min-width:0">' +
                  Icons.get('folder') +
                  '<strong class="truncate" title="' + C.esc(proj.name) + '">' + C.esc(proj.name) + '</strong>' +
                  C.badge(proj.status, C.toneForState(proj.status)) +
                '</div>' +
                '<div class="text-muted mono wrap-path" style="font-size:var(--text-metadata);margin-top:4px" title="' + C.esc(proj.path) + '">' + C.esc(proj.path) + ' · branch ' + C.esc(proj.branch) + ' · ' + C.esc(proj.lastOpened) + '</div>' +
              '</div>' +
              '<div class="nowrap" style="display:flex;gap:8px;align-items:center">' +
                '<button type="button" class="btn btn-compact" data-action="open-project" data-id="' + C.esc(proj.id) + '"' + (isMissing ? ' disabled' : '') + '>Mở Workspace</button>' +
                '<button type="button" class="icon-btn" data-action="remove-project" data-id="' + C.esc(proj.id) + '" aria-label="Xóa dự án ' + C.esc(proj.name) + ' khỏi danh sách">' + Icons.get('close') + '</button>' +
              '</div>' +
            '</div>'
          );
        }).join('')
      : '<div class="empty-state">' +
          Icons.get('folder') +
          '<div>Không có dự án gần đây</div>' +
          '<button type="button" class="btn btn-primary btn-compact" data-action="restore-workspace">Khôi phục Workspace mặc định</button>' +
        '</div>';

    return (
      '<div class="view-scroll">' +
        '<div class="welcome-container">' +
          '<div>' +
            '<h1 class="view-title">ORBIT IDE</h1>' +
            '<p class="view-subtitle">Local-first Agentic Workspace · Monolith Pure Utility Prototype</p>' +
          '</div>' +
          '<div class="toolbar">' +
            '<button type="button" class="btn btn-primary" data-action="open-project-modal">' + Icons.get('folder') + '<span>Mở thư mục (Ctrl+O)</span></button>' +
            '<button type="button" class="btn" data-action="restore-workspace">' + Icons.get('refresh') + '<span>Khôi phục Workspace</span></button>' +
            '<button type="button" class="btn" data-action="nav" data-view="settings">' + Icons.get('settings') + '<span>Cài đặt</span></button>' +
          '</div>' +
          '<div class="card card-flush">' +
            '<div class="panel-header">' +
              '<span class="section-title">Dự án gần đây</span>' +
              '<span class="text-muted" style="font-size:var(--text-metadata)">Local History</span>' +
            '</div>' +
            projectRows +
          '</div>' +
          '<div class="card" style="display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:12px">' +
            '<div style="display:flex;gap:12px;align-items:center;flex-wrap:wrap">' +
              C.badge('Providers Ready: ' + readyProviders + '/' + state.providers.length, readyProviders > 0 ? 'success' : 'error') +
              C.badge('Zero Cost Lock: ' + (state.settings.zeroCostLock ? 'ON' : 'OFF'), state.settings.zeroCostLock ? 'success' : 'warning') +
              C.badge('Queue: Sequential', 'info') +
            '</div>' +
            '<span class="text-muted" style="font-size:var(--text-metadata)">Nhấn Ctrl+K để mở Command Palette</span>' +
          '</div>' +
        '</div>' +
      '</div>'
    );
  }

  function renderExplorerTree(state) {
    var folders = state.files.filter(function (f) { return f.type === 'folder'; });
    var html = '<div class="tree-list" role="tree" aria-label="Cây thư mục dự án">';
    folders.forEach(function (folder) {
      var expanded = state.expandedFolders.indexOf(folder.id) !== -1;
      html +=
        '<button type="button" class="tree-item" role="treeitem" aria-expanded="' + expanded + '" style="padding-left:10px" data-action="toggle-folder" data-id="' + C.esc(folder.id) + '">' +
          Icons.get(expanded ? 'chevronDown' : 'chevronRight') +
          Icons.get('folder') +
          '<span>' + C.esc(folder.name) + '</span>' +
        '</button>';
      if (expanded) {
        var children = state.files.filter(function (f) { return f.parentId === folder.id; });
        children.forEach(function (file) {
          var isActive = state.activeTabId === file.id && state.activeView === 'editor';
          var gitColor = file.gitStatus === 'M' ? 'text-warning' : (file.gitStatus === 'A' ? 'text-success' : '');
          html +=
            '<button type="button" class="tree-item' + (isActive ? ' is-active' : '') + '" role="treeitem" style="padding-left:28px" data-action="open-file" data-id="' + C.esc(file.id) + '" title="' + C.esc(file.path || file.name) + '">' +
              Icons.get('file') +
              '<span class="truncate">' + C.esc(file.name) + '</span>' +
              (file.gitStatus ? '<span class="tree-git mono ' + gitColor + '">' + C.esc(file.gitStatus) + '</span>' : '') +
            '</button>';
        });
      }
    });
    html += '</div>';
    return html;
  }

  function renderEditor(state) {
    var tabHtml = '<div class="tab-bar" role="tablist" aria-label="Editor Tabs">';
    state.openTabs.forEach(function (fid) {
      var file = state.files.find(function (f) { return f.id === fid; });
      if (!file) return;
      var active = state.activeTabId === fid;
      tabHtml +=
        '<div class="tab-item' + (active ? ' is-active' : '') + '" role="tab" aria-selected="' + active + '">' +
          '<button type="button" class="tab-switch-btn" data-action="switch-tab" data-id="' + C.esc(fid) + '" title="' + C.esc(file.path || file.name) + '">' +
            Icons.get('file') +
            '<span class="truncate">' + C.esc(file.name) + '</span>' +
            (file.gitStatus === 'M' ? '<span class="tab-dirty-dot" title="Modified"></span>' : '') +
          '</button>' +
          '<button type="button" class="tab-close" data-action="close-tab" data-id="' + C.esc(fid) + '" aria-label="Đóng tab ' + C.esc(file.name) + '">' + Icons.get('close') + '</button>' +
        '</div>';
    });
    tabHtml += '</div>';

    var activeFile = state.files.find(function (f) { return f.id === state.activeTabId; });
    var bodyHtml = '';
    if (!activeFile) {
      bodyHtml =
        '<div class="view-scroll" style="justify-content:center;align-items:center">' +
          '<div class="empty-state" style="max-width:420px">' +
            Icons.get('file') +
            '<div>Không có file nào đang mở</div>' +
            '<div class="text-muted" style="font-size:var(--text-metadata)">Chọn file trong Explorer bên trái hoặc nhấn Ctrl+K</div>' +
            '<button type="button" class="btn btn-compact" data-action="open-file" data-id="file-main-rs">Mở src/main.rs</button>' +
          '</div>' +
        '</div>';
    } else {
      var lines = activeFile.content.split('\n');
      var wrapStyle = state.settings.editorWordWrap ? 'white-space:pre-wrap;word-break:break-word;' : '';
      bodyHtml = '<div class="editor-pane" tabindex="0" aria-label="Trình soạn thảo ' + C.esc(activeFile.path) + '">';
      lines.forEach(function (line, i) {
        bodyHtml +=
          '<div class="code-line">' +
            '<span class="code-gutter">' + (i + 1) + '</span>' +
            '<span class="code-content" style="' + wrapStyle + '">' + C.highlightLine(line, activeFile.language) + '</span>' +
          '</div>';
      });
      bodyHtml += '</div>';
    }
    return tabHtml + bodyHtml;
  }

  function renderBottomPanel(state) {
    var tabs = [
      { id: 'terminal', label: 'Terminal' },
      { id: 'problems', label: 'Problems (' + state.problems.length + ')' },
      { id: 'git', label: 'Git Status' }
    ];
    var head =
      '<div class="panel-header" style="padding:0 8px">' +
        '<div style="display:flex;align-items:center;gap:4px" role="tablist" aria-label="Bottom panel tabs">' +
          tabs.map(function (t) {
            var act = state.bottomTab === t.id;
            return '<button type="button" class="btn btn-compact ' + (act ? '' : 'btn-ghost') + '" role="tab" aria-selected="' + act + '" data-action="bottom-tab" data-id="' + t.id + '">' + C.esc(t.label) + '</button>';
          }).join('') +
        '</div>' +
        '<div style="display:flex;align-items:center;gap:4px">' +
          (state.bottomTab === 'terminal'
            ? '<div class="segmented">' +
                '<button type="button" class="segmented-btn' + (state.activeTerminalTab === 'shell' ? ' is-active' : '') + '" data-action="term-tab" data-id="shell">shell</button>' +
                '<button type="button" class="segmented-btn' + (state.activeTerminalTab === 'gateway' ? ' is-active' : '') + '" data-action="term-tab" data-id="gateway">gateway</button>' +
              '</div>'
            : '') +
          '<button type="button" class="icon-btn" data-action="toggle-bottom" aria-label="Thu gọn Bottom Panel">' + Icons.get('close') + '</button>' +
        '</div>' +
      '</div>';

    var body = '<div class="bottom-content">';
    if (state.bottomTab === 'terminal') {
      var term = state.terminalLines.find(function (t) { return t.tab === state.activeTerminalTab; }) || state.terminalLines[0];
      body += '<pre style="margin:0;white-space:pre-wrap;color:var(--text-secondary)">' + C.esc(term ? term.text : '') + '</pre>';
    } else if (state.bottomTab === 'problems') {
      body += '<table class="data-table"><thead><tr><th>File</th><th>Dòng</th><th>Mức độ</th><th>Mã</th><th>Thông điệp</th></tr></thead><tbody>';
      state.problems.forEach(function (p) {
        body += '<tr><td class="mono">' + C.esc(p.file) + '</td><td class="tabular">' + p.line + '</td><td>' + C.badge(p.severity, C.toneForState(p.severity)) + '</td><td class="mono">' + C.esc(p.code) + '</td><td>' + C.esc(p.message) + '</td></tr>';
      });
      body += '</tbody></table>';
    } else {
      var changed = state.files.filter(function (f) { return f.type === 'file' && f.gitStatus; });
      body += '<div style="display:flex;flex-direction:column;gap:6px">';
      changed.forEach(function (f) {
        body += '<div style="display:flex;align-items:center;justify-content:space-between;padding:4px 8px;border:1px solid var(--border-default);border-radius:4px">' +
          '<span class="mono">' + C.esc(f.path) + '</span>' +
          C.badge(f.gitStatus === 'M' ? 'Modified' : 'Added', f.gitStatus === 'M' ? 'warning' : 'success') +
        '</div>';
      });
      body += '</div>';
    }
    body += '</div>';
    return head + body;
  }

  function renderAgentWorkspace(state, isPanel) {
    var sess = state.sessions.find(function (s) { return s.id === state.activeSessionId; }) || state.sessions[0];
    var agentStates = [
      'Planning', 'Reading files', 'Editing files', 'Running tools', 'Testing',
      'Waiting approval', 'Rate limited', 'Switching provider', 'Restoring checkpoint',
      'Completed', 'Failed', 'Paused'
    ];
    var activeModel = state.models.find(function (m) { return m.id === (sess ? sess.modelId : state.selectedModelId); });

    var tabsHtml = '<div class="tab-bar" role="tablist" aria-label="Agent Sessions">';
    state.sessions.forEach(function (s) {
      var act = sess && s.id === sess.id;
      tabsHtml +=
        '<button type="button" class="tab-item' + (act ? ' is-active' : '') + '" role="tab" aria-selected="' + act + '" data-action="switch-session" data-id="' + C.esc(s.id) + '" title="' + C.esc(s.title) + '">' +
          Icons.get('agent') +
          '<span class="truncate">' + C.esc(s.title) + '</span>' +
        '</button>';
    });
    tabsHtml +=
      '<button type="button" class="icon-btn" style="margin:auto 6px" data-action="new-session" aria-label="Tạo Agent Session mới">' + Icons.get('plus') + '</button>' +
      (isPanel
        ? '<button type="button" class="icon-btn" style="margin:auto 4px auto auto" data-action="toggle-agent" aria-label="Thu gọn Agent Panel">' + Icons.get('close') + '</button>'
        : '') +
    '</div>';

    var eligibleModels = state.models.filter(function (m) { return Store.getModelEffectiveStatus(m).eligible; });
    var modelOptions = eligibleModels.length
      ? eligibleModels.map(function (m) {
          return '<option value="' + C.esc(m.id) + '"' + (activeModel && activeModel.id === m.id ? ' selected' : '') + '>' + C.esc(m.name) + '</option>';
        }).join('')
      : '<option value="" disabled selected>Không có model khả dụng</option>';

    var stateOptions = agentStates.map(function (st) {
      return '<option value="' + C.esc(st) + '"' + (sess && sess.status === st ? ' selected' : '') + '>' + C.esc(st) + '</option>';
    }).join('');

    var pauseControl = sess && ['Planning', 'Reading files', 'Editing files', 'Running tools', 'Testing', 'Switching provider'].indexOf(sess.status) !== -1
      ? '<button type="button" class="btn btn-compact btn-ghost" data-action="agent-pause" title="Pause">' + Icons.get('pause') + '<span>Pause</span></button>'
      : '';
    var resumeControl = sess && ['Paused', 'Rate limited', 'Failed', 'Restoring checkpoint'].indexOf(sess.status) !== -1
      ? '<button type="button" class="btn btn-compact btn-ghost" data-action="agent-resume" title="Resume">' + Icons.get('play') + '<span>Resume</span></button>'
      : '';
    var stopControl = sess && ['Completed', 'Failed', 'Paused'].indexOf(sess.status) === -1
      ? '<button type="button" class="btn btn-compact btn-danger" data-action="agent-stop" title="Stop">' + Icons.get('stop') + '<span>Stop</span></button>'
      : '';
    var agentOverflow = '<details class="agent-actions-overflow"><summary class="icon-btn" aria-label="More Agent actions" title="More Agent actions">⋯</summary><div class="agent-overflow-menu"><button type="button" class="btn btn-compact" data-action="run-failover"' + (state.failoverRunning ? ' disabled' : '') + '>Failover</button><button type="button" class="btn btn-compact" data-action="agent-restore-ckpt">Restore Checkpoint</button></div></details>';

    var controlsHtml =
      '<div class="agent-controls-bar">' +
        '<div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;min-width:0">' +
          (sess ? C.badge(sess.status, C.toneForState(sess.status)) : '') +
          '<select class="select select-compact agent-model-select" data-action="agent-model-select" aria-label="Chọn Model cho Agent">' + modelOptions + '</select>' +
          '<select class="select select-compact" data-action="agent-state-sim" aria-label="Mô phỏng trạng thái Agent">' + stateOptions + '</select>' +
        '</div>' +
        '<div style="display:flex;align-items:center;gap:4px;flex-wrap:wrap">' +
          pauseControl +
          resumeControl +
          stopControl +
          agentOverflow +
        '</div>' +
      '</div>';

    var timelineHtml = '<div class="timeline-scroll" aria-label="Agent Activity Timeline">';
    if (state.failoverRunning || state.failoverStatusText !== 'Sẵn sàng mô phỏng') {
      var isErrStatus = state.failoverStatusText.indexOf('Thất bại') !== -1;
      timelineHtml +=
        '<div class="' + (isErrStatus ? 'inline-error' : 'approval-strip') + '" style="' + (isErrStatus ? '' : 'border-color:var(--status-info)') + '">' +
          '<span class="wrap-path" style="font-size:var(--text-metadata)">' + C.esc(state.failoverStatusText) + '</span>' +
          (sess ? '<span class="mono text-muted nowrap" style="font-size:var(--text-metadata)">' + C.esc(sess.checkpointId) + '</span>' : '') +
        '</div>';
    }

    if (!sess || !sess.steps.length) {
      timelineHtml += '<div class="empty-state">' + Icons.get('agent') + '<div>Chưa có bước thực thi nào</div></div>';
    } else {
      sess.steps.forEach(function (step) {
        var tone = C.toneForState(step.state);
        var clsTone = tone === 'neutral' ? 'info' : tone;
        var showReasoning = step.reasoningOpen;
        var showOutput = step.outputOpen;
        timelineHtml +=
          '<div class="timeline-step is-' + clsTone + '">' +
            '<div class="timeline-head">' +
              '<div class="timeline-title">' +
                C.badge(step.state, tone) +
                '<span class="timeline-title-text" title="' + C.esc(step.title) + '">' + C.esc(step.title) + '</span>' +
              '</div>' +
              '<span class="tabular text-muted nowrap">' + C.esc(step.duration) + ' · ' + step.tokens + ' tok</span>' +
            '</div>' +
            (step.state === 'Waiting approval'
              ? '<div class="approval-strip">' +
                  '<span style="font-size:var(--text-metadata)">Cần xác nhận trước khi tiếp tục</span>' +
                  '<div style="display:flex;gap:6px">' +
                    '<button type="button" class="btn btn-primary btn-compact" data-action="agent-approve">Approve</button>' +
                    '<button type="button" class="btn btn-compact" data-action="agent-reject">Reject</button>' +
                  '</div>' +
                '</div>'
              : '') +
            '<div class="collapse-box">' +
              '<button type="button" class="collapse-trigger" aria-expanded="' + showReasoning + '" data-action="toggle-step-collapse" data-step="' + C.esc(step.id) + '" data-field="reasoningOpen">' +
                '<span class="truncate">' + (showReasoning ? '▾' : '▸') + ' Reasoning summary</span>' +
                '<span class="text-muted nowrap">' + (showReasoning ? 'Thu gọn' : 'Mặc định thu gọn') + '</span>' +
              '</button>' +
              (showReasoning ? '<div class="collapse-content">' + C.esc(step.reasoning) + '</div>' : '') +
            '</div>' +
            '<div class="collapse-box">' +
              '<button type="button" class="collapse-trigger" aria-expanded="' + showOutput + '" data-action="toggle-step-collapse" data-step="' + C.esc(step.id) + '" data-field="outputOpen">' +
                '<span class="truncate" title="' + C.esc(step.target) + '">' + (showOutput ? '▾' : '▸') + ' Tool output (' + C.esc(step.target) + ')</span>' +
                '<span class="text-muted nowrap">' + (showOutput ? 'Thu gọn' : 'Mặc định thu gọn') + '</span>' +
              '</button>' +
              (showOutput ? '<div class="collapse-content">' + C.esc(step.toolOutput) + '</div>' : '') +
            '</div>' +
          '</div>';
      });
    }
    timelineHtml += '</div>';

    var summaryHtml = sess
      ? '<div class="agent-summary">' +
          '<div style="display:flex;justify-content:space-between;gap:8px;flex-wrap:wrap">' +
            '<span><span class="text-muted">Checkpoint:</span> <span class="mono text-primary">' + C.esc(sess.checkpointId) + '</span></span>' +
            '<span><span class="text-muted">Duration:</span> <span class="tabular text-primary">' + sess.durationSec + 's</span></span>' +
            '<span><span class="text-muted">Tokens:</span> <span class="tabular text-primary">' + sess.tokensIn + ' in / ' + sess.tokensOut + ' out</span></span>' +
          '</div>' +
          '<div style="display:flex;justify-content:space-between;gap:8px;flex-wrap:wrap">' +
            '<span class="wrap-path"><span class="text-muted">Files:</span> <span class="text-secondary">' + C.esc(sess.fileChanges.length ? sess.fileChanges.join(', ') : 'Chưa thay đổi') + '</span></span>' +
            '<span class="nowrap"><span class="text-muted">Tests:</span> <span class="text-secondary">' + C.esc(sess.testResults) + '</span></span>' +
          '</div>' +
          '<div class="wrap-path"><span class="text-muted">Blocker:</span> <span class="' + (sess.blocker && sess.blocker !== 'Không có' ? 'text-error' : 'text-secondary') + '">' + C.esc(sess.blocker) + '</span></div>' +
        '</div>'
      : '';

    var composerHtml =
      '<div class="agent-composer-wrap">' +
        '<form class="agent-composer" data-action="agent-submit">' +
          '<textarea class="composer-input" id="agent-prompt-input" data-focus-id="agent-prompt-input" rows="2" placeholder="Nhập yêu cầu cho Agent hoặc thêm vào Task Queue..." aria-label="Prompt cho Agent">' + C.esc(state.layout.agentPromptDraft || '') + '</textarea>' +
          '<div class="composer-footer">' +
            '<button type="button" class="btn btn-compact btn-ghost" data-action="agent-restore-ckpt">Restore Checkpoint</button>' +
            '<div style="display:flex;gap:6px">' +
              '<button type="button" class="btn btn-compact" data-action="agent-add-queue">Add to Queue</button>' +
              '<button type="submit" class="btn btn-primary btn-compact">Run Prompt</button>' +
            '</div>' +
          '</div>' +
        '</form>' +
      '</div>';

    return '<div class="agent-body">' + tabsHtml + controlsHtml + timelineHtml + summaryHtml + composerHtml + '</div>';
  }

  return {
    renderWelcome: renderWelcome,
    renderExplorerTree: renderExplorerTree,
    renderEditor: renderEditor,
    renderBottomPanel: renderBottomPanel,
    renderAgentWorkspace: renderAgentWorkspace
  };
})();
