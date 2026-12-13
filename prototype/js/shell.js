window.Orbit = window.Orbit || {};

window.Orbit.Shell = (function () {
  var Icons = window.Orbit.Icons;
  var C = window.Orbit.Components;
  var Store = window.Orbit.Store;
  var Core = window.Orbit.ViewsCore;
  var AI = window.Orbit.ViewsAI;
  var Ops = window.Orbit.ViewsOps;

  function rememberCommand(state, commandId) {
    state.layout.recentCommands = Array.isArray(state.layout.recentCommands) ? state.layout.recentCommands : [];
    state.layout.recentCommands = [commandId].concat(state.layout.recentCommands.filter(function (id) { return id !== commandId; })).slice(0, 8);
  }

  function getCommands(state) {
    var cmds = [
      { id: 'cmd-quick-open', label: 'Go to File: Quick Open', aliases: ['quick open', 'file finder'], shortcut: 'Ctrl+P', run: function () { Store.openQuickOpen(); } },
      { id: 'cmd-save', label: 'File: Save Synthetic Buffer', aliases: ['save'], shortcut: 'Ctrl+S', run: function () { Store.saveFile(state.activeTabId); } },
      { id: 'cmd-save-all', label: 'File: Save All Synthetic Buffers', aliases: ['save all'], shortcut: 'Ctrl+K S', run: function () { Store.saveAllFiles(); } },
      { id: 'cmd-new-file', label: 'Explorer: New Synthetic File', aliases: ['new file'], shortcut: '', run: function () { Store.beginExplorerInput('file'); } },
      { id: 'cmd-new-folder', label: 'Explorer: New Synthetic Folder', aliases: ['new folder'], shortcut: '', run: function () { Store.beginExplorerInput('folder'); } },
      { id: 'cmd-refresh-explorer', label: 'Explorer: Refresh Synthetic Files', aliases: ['refresh explorer'], shortcut: '', run: function () { Store.showToast('Explorer refreshed (Synthetic FS).', 'info'); } },
      { id: 'cmd-welcome', label: 'View: Open Welcome & Projects', aliases: ['home', 'projects'], shortcut: 'Ctrl+O', run: function () { Store.setView('welcome'); } },
      { id: 'cmd-editor', label: 'View: Open Main Editor', aliases: ['code', 'editor'], shortcut: 'Ctrl+1', run: function () { Store.setView('editor'); } },
      { id: 'cmd-agent', label: 'View: Open Agent Workspace (Full)', aliases: ['agent', 'session'], shortcut: 'Ctrl+2', run: function () { Store.setView('agent'); } },
      { id: 'cmd-review', label: 'View: Open Code Review', aliases: ['review', 'diff', 'changes'], shortcut: 'Ctrl+Shift+D', run: function () { Store.setView('review'); } },
      { id: 'cmd-models', label: 'View: Open Model Intelligence', aliases: ['models', 'routing'], shortcut: 'Ctrl+3', run: function () { Store.setView('models'); } },
      { id: 'cmd-obs', label: 'View: Open AI Observatory', shortcut: 'Ctrl+4', run: function () { Store.setView('observatory'); } },
      { id: 'cmd-tasks', label: 'View: Open Task Workspace', aliases: ['tasks', 'queue', 'kanban'], shortcut: 'Ctrl+5', run: function () { Store.setView('tasks'); } },
      { id: 'cmd-prov', label: 'View: Open Provider Manager', shortcut: 'Ctrl+6', run: function () { Store.setView('providers'); } },
      { id: 'cmd-skills', label: 'View: Open Skills & MCP', shortcut: '', run: function () { Store.setView('skills'); } },
      { id: 'cmd-settings', label: 'View: Open Settings', aliases: ['preferences', 'configuration'], shortcut: 'Ctrl+,', run: function () { Store.setView('settings'); } },
      { id: 'cmd-sb', label: 'Quick Action: Toggle Sidebar', aliases: ['sidebar', 'panel'], shortcut: 'Ctrl+B', run: function () { Store.setLayout({ sidebarOpen: !state.layout.sidebarOpen }); } },
      { id: 'cmd-ap', label: 'Quick Action: Toggle Agent Panel', aliases: ['agent panel', 'pin'], shortcut: 'Ctrl+Shift+A', run: function () { Store.setLayout({ agentOpen: !state.layout.agentOpen }); } },
      { id: 'cmd-bt', label: 'Quick Action: Toggle Bottom Terminal', aliases: ['terminal', 'bottom panel'], shortcut: 'Ctrl+`', run: function () { Store.setLayout({ bottomOpen: !state.layout.bottomOpen }); } },
      { id: 'cmd-dnd', label: 'Quick Action: Toggle Do Not Disturb', aliases: ['dnd', 'notifications'], shortcut: '', run: function () { state.layout.notifications = state.layout.notifications || { items: [], dnd: false, historyOpen: false }; state.layout.notifications.dnd = !state.layout.notifications.dnd; Store.notify('notification'); } },
      { id: 'cmd-focus', label: 'Quick Action: Focus Workspace', aliases: ['focus mode', 'distraction free'], shortcut: '', run: function () { state.layout.workspaceMode = 'Focus'; state.layout.sidebarOpen = false; state.layout.bottomOpen = false; state.layout.agentOpen = false; Store.notify('layout'); } },
      { id: 'cmd-zcl', label: 'Policy: Toggle Zero Cost Lock (' + (state.settings.zeroCostLock ? 'ON' : 'OFF') + ')', shortcut: '', run: function () { Store.toggleZeroCostLock(); } },
      { id: 'cmd-fo', label: 'Scenario: Run Automatic Model Failover', shortcut: '', run: function () { Store.runFailoverScenario(); } },
      { id: 'cmd-auto', label: 'Model: Auto Select Best Available', shortcut: '', run: function () { Store.setRoutingMode(state.settings.routingMode); } }
    ];
    state.files.forEach(function (f) {
      if (f.type === 'file') {
        cmds.push({
          id: 'open-' + f.id,
          label: '@ File: ' + f.path,
          shortcut: '',
          run: function () { Store.openFileTab(f.id); }
        });
      }
    });
    cmds.forEach(function (command) {
      var run = command.run;
      command.run = function () {
        rememberCommand(state, command.id);
        return run();
      };
    });
    return cmds;
  }

  function renderMainStage(state) {
    if (state.activeView === 'welcome') return Core.renderWelcome(state);
    if (state.activeView === 'agent') return Core.renderAgentWorkspace(state, false);
    if (state.activeView === 'review') return Core.renderChangeReviewWorkspace(state);
    if (state.activeView === 'models') return AI.renderModelIntelligence(state);
    if (state.activeView === 'observatory') return AI.renderObservatory(state);
    if (state.activeView === 'tasks') return Ops.renderTaskWorkspace(state);
    if (state.activeView === 'providers') return Ops.renderProviders(state);
    if (state.activeView === 'skills') return Ops.renderSkillsAndMcp(state);
    if (state.activeView === 'settings') return Ops.renderSettings(state);
    return Core.renderEditor(state);
  }

  function renderPalette(state) {
    if (!state.paletteOpen) return '';
    var cmds = state.paletteMode === 'files' ? state.files.filter(function (file) { return file.type === 'file'; }).map(function (file) { return { id: 'quick-open-' + file.id, label: file.path, aliases: [file.name], shortcut: '', run: function () { Store.openFileTab(file.id); } }; }) : getCommands(state);
    var q = state.paletteQuery.trim().toLowerCase();
    var filtered = q ? cmds.filter(function (c) { return (c.label + ' ' + (c.aliases || []).join(' ')).toLowerCase().indexOf(q) !== -1; }) : cmds;
    if (!q && Array.isArray(state.layout.recentCommands) && state.layout.recentCommands.length) {
      filtered.sort(function (a, b) {
        var ai = state.layout.recentCommands.indexOf(a.id);
        var bi = state.layout.recentCommands.indexOf(b.id);
        return (ai === -1 ? 999 : ai) - (bi === -1 ? 999 : bi);
      });
    }
    var activeIdx = Math.min(state.paletteIndex, Math.max(0, filtered.length - 1));
    var listHtml = filtered.length
      ? filtered.map(function (c, idx) {
          return (
            '<button type="button" class="palette-item' + (idx === activeIdx ? ' is-selected' : '') + '" role="option" aria-selected="' + (idx === activeIdx) + '" data-action="run-palette-cmd" data-cmd-id="' + C.esc(c.id) + '" title="' + C.esc(c.label) + '">' +
              '<span class="truncate">' + C.esc(c.label) + '</span>' +
              '<span class="mono text-muted nowrap" style="font-size:var(--text-metadata)">' + C.esc(c.shortcut) + '</span>' +
            '</button>'
          );
        }).join('')
      : '<div style="padding:16px;text-align:center" class="text-muted">Không tìm thấy lệnh phù hợp</div>';

    return (
      '<div class="modal-backdrop" data-action="close-palette-backdrop">' +
        '<div class="modal-dialog palette-dialog" role="dialog" aria-modal="true" aria-label="Command Palette">' +
          '<div class="palette-input-wrap">' +
            '<input type="text" class="input" id="palette-search-input" data-focus-id="palette-search-input" style="width:100%" placeholder="Gõ lệnh, > action, @ file..." value="' + C.esc(state.paletteQuery) + '" data-action="palette-input" aria-label="Tìm kiếm lệnh trong Command Palette">' +
          '</div>' +
          '<div class="palette-list" role="listbox">' + listHtml + '</div>' +
          '<div class="palette-footer"><span>↑↓ Di chuyển · ↵ Thực thi · Esc Đóng</span><span>' + filtered.length + ' kết quả</span></div>' +
        '</div>' +
      '</div>'
    );
  }

  function renderShell(state) {
    var proj = state.projects.find(function (p) { return p.id === state.activeProjectId; });
    var activeModel = state.models.find(function (m) { return m.id === state.selectedModelId; });
    var runningTask = state.tasks.find(function (t) { return t.state === 'Running'; });
    var activeSession = state.sessions.find(function (s) { return s.id === state.activeSessionId; });
    var isEditorView = state.activeView === 'editor';
    var showSidebar = isEditorView && state.layout.sidebarOpen;
    var showBottom = isEditorView && state.layout.bottomOpen;
    var showAgentPanel = state.activeView !== 'welcome' && state.activeView !== 'agent' && (state.layout.agentOpen || state.layout.agentPinned);
    var activityExpanded = !!state.layout.activityBarExpanded;

    var topNav = [
      { id: 'editor', icon: 'files', label: 'Main Editor' },
      { id: 'agent', icon: 'agent', label: 'Agent Workspace' },
      { id: 'tasks', icon: 'tasks', label: 'Task Workspace' },
      { id: 'models', icon: 'models', label: 'Model Intelligence' },
      { id: 'observatory', icon: 'observatory', label: 'AI Observatory' },
      { id: 'welcome', icon: 'home', label: 'Welcome & Projects' }
    ];
    var bottomNav = [
      { id: 'providers', icon: 'providers', label: 'Provider Manager' },
      { id: 'skills', icon: 'skills', label: 'Skills & MCP' },
      { id: 'settings', icon: 'settings', label: 'Settings' }
    ];

    var quotaText = activeModel && activeModel.quotaRemaining != null ? activeModel.quotaRemaining + '%' : 'Unknown';

    return (
      '<header class="title-bar" role="banner">' +
        '<div class="title-bar-left">' +
          '<button type="button" class="brand-mark" data-action="nav" data-view="welcome" aria-label="Mở Welcome & Projects">' +
            Icons.get('orbit') +
            '<span>Orbit IDE</span>' +
          '</button>' +
          '<span class="text-muted">/</span>' +
          '<span class="mono text-secondary truncate" style="font-size:var(--text-metadata)" title="' + C.esc(proj ? proj.name : 'No Workspace') + '">' + C.esc(proj ? proj.name : 'No Workspace') + '</span>' +
        '</div>' +
        '<div class="title-bar-center">' +
          '<button type="button" class="palette-trigger" data-action="open-palette" aria-label="Mở Command Palette">' +
            '<span class="truncate">Tìm lệnh, file, view...</span>' +
            '<span class="mono nowrap">Ctrl+K</span>' +
          '</button>' +
        '</div>' +
        '<div class="title-bar-right">' +
          '<button type="button" class="icon-btn" data-action="toggle-sidebar" aria-pressed="' + state.layout.sidebarOpen + '" aria-label="Ẩn/hiện Sidebar (Ctrl+B)" title="Sidebar (Ctrl+B)">' + Icons.get('sidebar') + '</button>' +
          '<button type="button" class="icon-btn" data-action="toggle-bottom" aria-pressed="' + state.layout.bottomOpen + '" aria-label="Ẩn/hiện Terminal (Ctrl+`)" title="Bottom Panel (Ctrl+`)">' + Icons.get('panelBottom') + '</button>' +
          '<button type="button" class="icon-btn" data-action="toggle-agent" aria-pressed="' + state.layout.agentOpen + '" aria-label="Ẩn/hiện Agent Panel (Ctrl+Shift+A)" title="Agent Panel (Ctrl+Shift+A)">' + Icons.get('panelRight') + '</button>' +
          '<select class="select select-compact workspace-mode-select" data-focus-id="workspace-mode-select" data-action="workspace-mode" aria-label="Workspace mode" title="Workspace mode">' +
            ['Coding', 'Agent', 'Management', 'Focus'].map(function (mode) { return '<option value="' + mode + '"' + (state.layout.workspaceMode === mode ? ' selected' : '') + '>' + mode + '</option>'; }).join('') +
          '</select>' +
          '<button type="button" class="icon-btn" data-action="toggle-agent-pin" aria-pressed="' + !!state.layout.agentPinned + '" aria-label="Pin Agent Panel" title="Pin Agent Panel">' + Icons.get('pin') + '</button>' +
          '<button type="button" class="icon-btn" data-action="toggle-activity-expanded" aria-pressed="' + activityExpanded + '" aria-label="Expand Activity Bar" title="Expand Activity Bar">☰</button>' +
        '</div>' +
      '</header>' +
      '<div class="workspace-body">' +
        '<nav class="activity-bar' + (activityExpanded ? ' is-expanded' : '') + '" aria-label="Điều hướng chính">' +
          '<div class="activity-group">' +
            topNav.map(function (n) {
              var act = state.activeView === n.id;
              return '<button type="button" class="activity-btn' + (act ? ' is-active' : '') + '" data-action="nav" data-view="' + n.id + '" aria-label="' + C.esc(n.label) + '" title="' + C.esc(n.label) + '" aria-current="' + (act ? 'page' : 'false') + '">' + Icons.get(n.icon) + '<span class="activity-label">' + C.esc(n.label) + '</span></button>';
            }).join('') +
          '</div>' +
          '<div class="activity-group">' +
            bottomNav.map(function (n) {
              var act = state.activeView === n.id;
              return '<button type="button" class="activity-btn' + (act ? ' is-active' : '') + '" data-action="nav" data-view="' + n.id + '" aria-label="' + C.esc(n.label) + '" title="' + C.esc(n.label) + '" aria-current="' + (act ? 'page' : 'false') + '">' + Icons.get(n.icon) + '<span class="activity-label">' + C.esc(n.label) + '</span></button>';
            }).join('') +
          '</div>' +
        '</nav>' +
        '<aside class="sidebar-panel' + (showSidebar ? '' : ' is-collapsed') + '" style="width:' + state.layout.sidebarWidth + 'px" aria-label="File Explorer">' +
          '<div class="panel-header">' +
            '<span class="panel-heading">Explorer</span>' +
            '<button type="button" class="icon-btn" data-action="toggle-sidebar" aria-label="Thu gọn Sidebar">' + Icons.get('close') + '</button>' +
          '</div>' +
          Core.renderExplorerTree(state) +
        '</aside>' +
        Core.renderExplorerContextMenu(state) +
        '<div class="resize-handle-v' + (showSidebar ? '' : ' is-hidden') + '" role="separator" aria-orientation="vertical" aria-label="Chỉnh độ rộng Sidebar" aria-valuemin="180" aria-valuemax="420" aria-valuenow="' + state.layout.sidebarWidth + '" tabindex="0" data-resize="sidebar"></div>' +
        '<main class="main-column" tabindex="-1" aria-label="Vùng làm việc chính">' +
          '<div class="primary-stage">' + renderMainStage(state) + '</div>' +
          '<div class="resize-handle-h' + (showBottom ? '' : ' is-hidden') + '" role="separator" aria-orientation="horizontal" aria-label="Chỉnh chiều cao Terminal" aria-valuemin="120" aria-valuemax="480" aria-valuenow="' + state.layout.bottomHeight + '" tabindex="0" data-resize="bottom"></div>' +
          '<section class="bottom-panel' + (showBottom ? '' : ' is-collapsed') + '" style="height:' + state.layout.bottomHeight + 'px" aria-label="Terminal và Problems">' +
            Core.renderBottomPanel(state) +
          '</section>' +
        '</main>' +
        '<div class="resize-handle-v' + (showAgentPanel ? '' : ' is-hidden') + '" role="separator" aria-orientation="vertical" aria-label="Chỉnh độ rộng Agent Panel" aria-valuemin="260" aria-valuemax="640" aria-valuenow="' + state.layout.agentWidth + '" tabindex="0" data-resize="agent"></div>' +
        '<aside class="agent-panel' + (showAgentPanel ? '' : ' is-collapsed') + '" style="width:' + state.layout.agentWidth + 'px" aria-label="Agent Workspace Panel">' +
          Core.renderAgentWorkspace(state, true) +
        '</aside>' +
      '</div>' +
      '<footer class="status-bar" role="contentinfo">' +
        '<div class="status-group">' +
          '<button type="button" class="status-pill" data-action="nav" data-view="editor">' + Icons.get('git') + '<span class="mono truncate">' + C.esc(proj ? proj.branch : 'no-repo') + '</span></button>' +
          '<button type="button" class="status-pill" data-action="toggle-zero-cost">' + Icons.get('lock') + '<span class="' + (state.settings.zeroCostLock ? 'text-success' : 'text-warning') + '">Zero Cost: ' + (state.settings.zeroCostLock ? 'ON' : 'OFF') + '</span></button>' +
          '<button type="button" class="status-pill notification-bell" data-action="toggle-notification-history" aria-label="Mở Notification Center" title="Notification Center">' + Icons.get('bell') + '<span class="notification-bell-count">' + ((state.layout.notifications && state.layout.notifications.items && state.layout.notifications.items.length) || '') + '</span></button>' +
          '<button type="button" class="status-pill" data-action="toggle-notification-history" aria-label="Mở Notification Center">Notifications</button>' +
          (!showAgentPanel && activeSession && activeSession.status !== 'Paused' ? '<button type="button" class="status-pill text-info" data-action="nav" data-view="agent" title="Agent status while panel hidden"><span class="truncate">Agent: ' + C.esc(activeSession.status) + '</span></button>' : '') +
          '<button type="button" class="status-pill" data-action="nav" data-view="tasks"><span class="truncate">Task: ' + C.esc(runningTask ? runningTask.id : 'Idle') + '</span></button>' +
          (state.toast ? '<span class="status-pill ' + (state.toast.tone === 'error' ? 'text-error' : (state.toast.tone === 'warning' ? 'text-warning' : 'text-info')) + '" title="' + C.esc(state.toast.message) + '"><span class="truncate">' + C.esc(state.toast.message) + '</span></span>' : '') +
        '</div>' +
        '<div class="status-group">' +
          '<button type="button" class="status-pill" data-action="nav" data-view="models" title="' + C.esc(activeModel ? activeModel.name : 'None') + '"><span class="truncate">' + C.esc(state.settings.routingMode) + ': ' + C.esc(activeModel ? activeModel.name : 'None') + '</span></button>' +
          '<button type="button" class="status-pill tabular" data-action="nav" data-view="observatory"><span class="nowrap">' + state.observatory.tokPerSec + ' t/s · Quota ' + quotaText + '</span></button>' +
          '<button type="button" class="status-pill" data-action="toggle-bottom">' + Icons.get('terminal') + '<span>Terminal</span></button>' +
        '</div>' +
      '</footer>'
    );
  }

  return {
    getCommands: getCommands,
    renderShell: renderShell,
    renderPalette: renderPalette
  };
})();
