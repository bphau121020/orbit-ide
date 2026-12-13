window.Orbit = window.Orbit || {};

window.Orbit.ViewsOps = (function () {
  var Icons = window.Orbit.Icons;
  var C = window.Orbit.Components;
  var Store = window.Orbit.Store;

  var TASK_STATES = ['Backlog', 'Queued', 'Running', 'Blocked', 'Review', 'Done', 'Failed'];

  function renderTaskActions(t, state) {
    var btns = [];
    var secondary = [];
    var depsDone = Store.areDependenciesDone(t);
    var hasOtherRunning = state.tasks.some(function (x) { return x.state === 'Running' && x.id !== t.id; });
    if (t.state === 'Running') {
      btns.push('<button type="button" class="btn btn-compact" data-action="task-act" data-act="pause" data-id="' + C.esc(t.id) + '">Pause</button>');
      btns.push('<button type="button" class="btn btn-compact btn-primary" data-action="task-act" data-act="complete" data-id="' + C.esc(t.id) + '">Done</button>');
    } else if (t.state === 'Queued') {
      var startDisabled = !depsDone || (state.settings.sequentialQueue && hasOtherRunning);
      btns.push('<button type="button" class="btn btn-compact" data-action="task-act" data-act="resume" data-id="' + C.esc(t.id) + '"' + (startDisabled ? ' disabled' : '') + '>Start</button>');
      btns.push('<button type="button" class="icon-btn" data-action="task-reorder" data-dir="-1" data-id="' + C.esc(t.id) + '" aria-label="Đẩy lên trên">' + Icons.get('arrowUp') + '</button>');
      btns.push('<button type="button" class="icon-btn" data-action="task-reorder" data-dir="1" data-id="' + C.esc(t.id) + '" aria-label="Đẩy xuống dưới">' + Icons.get('arrowDown') + '</button>');
    } else if (t.state === 'Blocked') {
      btns.push('<button type="button" class="btn btn-compact" disabled title="Bị chặn bởi dependency">Blocked</button>');
    } else if (t.state === 'Failed') {
      btns.push('<button type="button" class="btn btn-compact" data-action="task-act" data-act="retry" data-id="' + C.esc(t.id) + '">Retry</button>');
    } else if (t.state === 'Backlog') {
      btns.push('<button type="button" class="btn btn-compact" data-action="task-act" data-act="resume" data-id="' + C.esc(t.id) + '"' + (!depsDone ? ' disabled' : '') + '>Queue</button>');
    } else if (t.state === 'Review') {
      btns.push('<button type="button" class="btn btn-compact btn-primary" data-action="task-act" data-act="complete" data-id="' + C.esc(t.id) + '">Approve</button>');
    }
    if (t.state !== 'Done' && t.state !== 'Backlog') {
      secondary.push('<button type="button" class="btn btn-compact btn-ghost" data-action="task-act" data-act="cancel" data-id="' + C.esc(t.id) + '">Cancel</button>');
    }
    secondary.push('<button type="button" class="btn btn-compact btn-ghost" data-action="edit-task-modal" data-id="' + C.esc(t.id) + '">Edit</button>');
    return btns.join('') + '<details class="task-actions-overflow"><summary class="icon-btn" aria-label="More task actions" title="More task actions">⋯</summary><div class="task-overflow-menu">' + secondary.join('') + '</div></details>';
  }

  function renderTaskWorkspace(state) {
    var selectedTask = state.tasks.find(function (t) { return t.id === state.selectedTaskId; }) || state.tasks[0];
    var runningCount = state.tasks.filter(function (t) { return t.state === 'Running'; }).length;

    var boardHtml = '';
    if (state.taskViewMode === 'kanban') {
      boardHtml = '<div class="kanban-board" role="region" aria-label="Kanban Board">';
      TASK_STATES.forEach(function (col) {
        var colTasks = state.tasks.filter(function (t) { return t.state === col; });
        boardHtml +=
          '<div class="kanban-col">' +
            '<div class="kanban-col-head"><span>' + C.esc(col) + '</span><span class="tabular">' + colTasks.length + '</span></div>' +
            '<div class="kanban-col-body">' +
              (colTasks.length
                ? colTasks.map(function (t) {
                    var cls = 'task-card is-' + t.state.toLowerCase();
                    var isSel = selectedTask && selectedTask.id === t.id;
                    return (
                      '<div class="' + cls + '" tabindex="0" data-action="select-task" data-task-id="' + C.esc(t.id) + '" data-task-state="' + C.esc(t.state) + '" style="' + (isSel ? 'border-color:var(--border-focus);' : '') + '">' +
                        '<div style="display:flex;align-items:center;justify-content:space-between;gap:4px">' +
                          '<span class="mono text-secondary" style="font-size:var(--text-metadata)">' + C.esc(t.id) + '</span>' +
                          C.badge(t.priority, t.priority === 'P0' ? 'error' : (t.priority === 'P1' ? 'warning' : 'neutral')) +
                        '</div>' +
                        '<div class="wrap-path" style="font-weight:500" title="' + C.esc(t.title) + '">' + C.esc(t.title) + '</div>' +
                        (t.dependencies && t.dependencies.length ? '<div class="text-muted mono wrap-path" style="font-size:var(--text-metadata)">Dep: ' + C.esc(t.dependencies.join(', ')) + '</div>' : '') +
                        '<div style="display:flex;flex-wrap:wrap;gap:4px;margin-top:2px">' + renderTaskActions(t, state) + '</div>' +
                      '</div>'
                    );
                  }).join('')
                : '<div class="text-muted" style="font-size:var(--text-metadata);padding:8px">Trống</div>') +
            '</div>' +
          '</div>';
      });
      boardHtml += '</div>';
    } else {
      boardHtml = state.tasks.length
        ? '<div class="table-wrap">' +
            '<table class="data-table">' +
              '<thead><tr><th>ID</th><th>Tiêu đề</th><th>Trạng thái</th><th>Priority</th><th>Dependencies</th><th>Hành động</th></tr></thead>' +
              '<tbody>' +
                state.tasks.map(function (t) {
                  var isSel = selectedTask && selectedTask.id === t.id;
                  return (
                    '<tr class="' + (isSel ? 'is-selected' : '') + '" tabindex="0" data-action="select-task" data-task-id="' + C.esc(t.id) + '" data-task-state="' + C.esc(t.state) + '">' +
                      '<td class="mono nowrap">' + C.esc(t.id) + '</td>' +
                      '<td class="wrap-path" style="max-width:340px"><strong>' + C.esc(t.title) + '</strong></td>' +
                      '<td>' + C.badge(t.state, C.toneForState(t.state)) + '</td>' +
                      '<td>' + C.badge(t.priority, t.priority === 'P0' ? 'error' : 'neutral') + '</td>' +
                      '<td class="mono text-secondary">' + C.esc(t.dependencies.length ? t.dependencies.join(', ') : '—') + '</td>' +
                      '<td><div style="display:flex;gap:4px;flex-wrap:wrap">' + renderTaskActions(t, state) + '</div></td>' +
                    '</tr>'
                  );
                }).join('') +
              '</tbody>' +
            '</table>' +
          '</div>'
        : '<div class="empty-state"><div>Task Queue đang trống</div><button type="button" class="btn btn-primary btn-compact" data-action="create-task-modal">Create Task</button></div>';
    }

    var detailHtml = selectedTask
      ? '<div class="card">' +
          '<div style="display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;margin-bottom:6px">' +
            '<div style="display:flex;align-items:center;gap:8px;min-width:0;flex:1;flex-wrap:wrap">' +
              '<span class="mono text-secondary nowrap">' + C.esc(selectedTask.id) + '</span>' +
              '<strong class="wrap-path">' + C.esc(selectedTask.title) + '</strong>' +
              C.badge(selectedTask.state, C.toneForState(selectedTask.state)) +
              C.badge(selectedTask.priority, 'neutral') +
            '</div>' +
            '<span class="text-muted" style="font-size:var(--text-metadata)">Phím Alt+↑/↓ để sắp xếp lại task Queued đang chọn</span>' +
          '</div>' +
          '<div class="text-secondary wrap-path">' + C.esc(selectedTask.description || 'Không có mô tả chi tiết.') + '</div>' +
          '<div class="text-muted" style="font-size:var(--text-metadata);margin-top:6px">Dependencies: ' + C.esc(selectedTask.dependencies.length ? selectedTask.dependencies.join(', ') : 'Không có') + '</div>' +
        '</div>'
      : '';

    return (
      '<div class="view-scroll">' +
        '<div class="view-header">' +
          '<div>' +
            '<h1 class="view-title">Task Workspace</h1>' +
            '<p class="view-subtitle">Quản lý hàng đợi công việc tuần tự (Sequential Execution: ' + (state.settings.sequentialQueue ? 'ON, tối đa 1 Running' : 'OFF') + ' · Running: ' + runningCount + ')</p>' +
          '</div>' +
          '<div class="toolbar">' +
            '<div class="segmented" role="group" aria-label="Chế độ xem task">' +
              '<button type="button" class="segmented-btn' + (state.taskViewMode === 'kanban' ? ' is-active' : '') + '" data-action="task-view-mode" data-id="kanban">Kanban</button>' +
              '<button type="button" class="segmented-btn' + (state.taskViewMode === 'list' ? ' is-active' : '') + '" data-action="task-view-mode" data-id="list">List View</button>' +
            '</div>' +
            '<button type="button" class="btn" data-action="toggle-queue-pause">' + Icons.get(state.queuePaused ? 'play' : 'pause') + '<span>' + (state.queuePaused ? 'Resume Queue' : 'Pause Queue') + '</span></button>' +
            '<button type="button" class="btn btn-primary" data-action="create-task-modal">' + Icons.get('plus') + '<span>Create Task</span></button>' +
          '</div>' +
        '</div>' +
        boardHtml +
        detailHtml +
      '</div>'
    );
  }

  function renderProviders(state) {
    var selected = state.providers.find(function (p) { return p.id === state.selectedProviderId; }) || state.providers[0];
    var listHtml = state.providers.map(function (p) {
      var active = selected && p.id === selected.id;
      var mCount = state.models.filter(function (m) { return m.providerId === p.id; }).length;
      return (
        '<button type="button" class="split-item' + (active ? ' is-active' : '') + '" data-action="select-provider" data-id="' + C.esc(p.id) + '">' +
          '<div style="min-width:0;flex:1">' +
            '<div class="truncate" style="font-weight:500" title="' + C.esc(p.name) + '">' + C.esc(p.name) + '</div>' +
            '<div class="text-muted truncate" style="font-size:var(--text-metadata)">' + mCount + ' models · ' + C.esc(p.quotaStatus) + '</div>' +
          '</div>' +
          C.badge(p.enabled ? p.status : 'Disabled', C.toneForState(p.enabled ? p.status : 'Disabled')) +
        '</button>'
      );
    }).join('');

    var selModels = selected ? state.models.filter(function (m) { return m.providerId === selected.id; }).length : 0;
    var detailHtml = selected
      ? '<div class="card" style="display:flex;flex-direction:column;gap:16px">' +
          '<div style="display:flex;align-items:center;justify-content:space-between;gap:12px">' +
            '<div>' +
              '<h2 style="margin:0;font-size:calc(16px * var(--font-scale))">' + C.esc(selected.name) + '</h2>' +
              '<div class="text-muted" style="font-size:var(--text-metadata)">' + selModels + ' models đã đăng ký · Quota: ' + C.esc(selected.quotaStatus) + '</div>' +
            '</div>' +
            '<div style="display:flex;align-items:center;gap:8px">' +
              C.badge(selected.enabled ? selected.status : 'Disabled', C.toneForState(selected.enabled ? selected.status : 'Disabled')) +
              C.switchControl('prov-enable-switch', selected.enabled, 'Bật/tắt provider ' + selected.name, 'success', false) +
            '</div>' +
          '</div>' +
          '<div style="display:flex;flex-direction:column;gap:6px">' +
            '<label for="prov-endpoint" class="text-secondary" style="font-size:var(--text-metadata)">Endpoint URL</label>' +
            '<input id="prov-endpoint" class="input mono" value="' + C.esc(selected.endpoint) + '" data-action="provider-endpoint" data-id="' + C.esc(selected.id) + '">' +
          '</div>' +
          '<div style="display:flex;flex-direction:column;gap:6px">' +
            '<label for="prov-cred" class="text-secondary" style="font-size:var(--text-metadata)">Credential (Masked — không lưu API key thật vào LocalStorage)</label>' +
            '<div style="display:flex;gap:8px">' +
              '<input id="prov-cred" type="password" class="input mono" style="flex:1" placeholder="' + C.esc(selected.credentialMask) + '" value="" data-focus-id="prov-cred">' +
              '<button type="button" class="btn" data-action="save-provider-mask" data-id="' + C.esc(selected.id) + '">Cập nhật Mask</button>' +
            '</div>' +
          '</div>' +
          '<div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding-top:8px;border-top:1px solid var(--border-default)">' +
            '<span class="text-muted" style="font-size:var(--text-metadata)">Reset Time: ' + C.esc(selected.resetTime || '—') + '</span>' +
            '<button type="button" class="btn btn-primary" data-action="test-provider" data-id="' + C.esc(selected.id) + '"' + (!selected.enabled ? ' disabled' : '') + '>' + Icons.get('refresh') + '<span>Test Connection (Mock)</span></button>' +
          '</div>' +
        '</div>'
      : '<div class="empty-state">Chọn một provider để cấu hình</div>';

    return (
      '<div class="view-scroll">' +
        '<div class="view-header">' +
          '<div>' +
            '<h1 class="view-title">Provider Manager</h1>' +
            '<p class="view-subtitle">Quản lý Unified AI Gateway providers cục bộ (không gọi mạng)</p>' +
          '</div>' +
          '<button type="button" class="btn btn-primary" data-action="add-provider-modal">' + Icons.get('plus') + '<span>Add Provider</span></button>' +
        '</div>' +
        '<div class="split-layout">' +
          '<div class="split-list">' + listHtml + '</div>' +
          '<div>' + detailHtml + '</div>' +
        '</div>' +
      '</div>'
    );
  }

  function renderSkillsAndMcp(state) {
    var sel = state.skillsAndMcp.find(function (s) { return s.id === state.selectedSkillId; }) || state.skillsAndMcp[0];
    var rows = state.skillsAndMcp.map(function (item) {
      var isSel = sel && sel.id === item.id;
      var isUnavailable = item.status === 'Unavailable';
      return (
        '<tr class="' + (isSel ? 'is-selected' : '') + (isUnavailable ? ' is-disabled' : '') + '">' +
          '<td><button type="button" style="font-weight:500;text-align:left" data-action="select-skill" data-id="' + C.esc(item.id) + '">' + C.esc(item.name) + '</button></td>' +
          '<td>' + C.badge(item.kind, 'neutral') + '</td>' +
          '<td>' + C.badge(item.status, C.toneForState(item.status)) + '</td>' +
          '<td>' + (item.kind === 'MCP' ? C.badge(item.mcpState, C.toneForState(item.mcpState)) : '<span class="text-muted">—</span>') + '</td>' +
          '<td>' + (item.onDemand ? C.badge('On-demand', 'info') : C.badge('Eager', 'neutral')) + '</td>' +
          '<td>' + C.badge(item.sourceType, item.sourceType.indexOf('Missing') !== -1 ? 'warning' : 'neutral') + '</td>' +
          '<td>' + C.switchControl('sk-toggle-' + item.id, item.enabled, 'Bật/tắt ' + item.name, 'default', isUnavailable) + '</td>' +
        '</tr>'
      );
    }).join('');

    var detail = sel
      ? '<div class="card" style="display:flex;flex-direction:column;gap:10px">' +
          '<div style="display:flex;align-items:center;justify-content:space-between;gap:8px">' +
            '<strong>' + C.esc(sel.name) + ' (' + C.esc(sel.kind) + ')</strong>' +
            C.badge(sel.enabled ? 'Enabled' : (sel.status === 'Unavailable' ? 'Unavailable' : 'Disabled'), C.toneForState(sel.enabled ? 'Active' : sel.status)) +
          '</div>' +
          '<div class="text-secondary">' + C.esc(sel.description) + '</div>' +
          '<div class="text-muted" style="font-size:var(--text-metadata)">Nguồn dữ liệu: ' + C.esc(sel.sourceType) + ' · On-demand loading: ' + (sel.onDemand ? 'Bật' : 'Tắt') + '</div>' +
        '</div>'
      : '';

    return (
      '<div class="view-scroll">' +
        '<div class="view-header">' +
          '<div>' +
            '<h1 class="view-title">Skills & MCP</h1>' +
            '<p class="view-subtitle">Phân biệt trạng thái môi trường thực tế và trạng thái mô phỏng MCP</p>' +
          '</div>' +
        '</div>' +
        '<div class="table-wrap">' +
          '<table class="data-table">' +
            '<thead><tr><th>Tên</th><th>Loại</th><th>Cài đặt</th><th>MCP State</th><th>Loading</th><th>Phân loại dữ liệu</th><th>Kích hoạt</th></tr></thead>' +
            '<tbody>' + rows + '</tbody>' +
          '</table>' +
        '</div>' +
        detail +
      '</div>'
    );
  }

  function renderSettings(state) {
    var categories = [
      'Appearance', 'Editor', 'Agent', 'Model Routing',
      'Token Optimization', 'Providers', 'Skills & MCP', 'Performance', 'Notifications', 'Keybindings'
    ];
    var s = state.settings;
    var items = [
      { cat: 'Appearance', key: 'fontScale', label: 'Font Scaling', desc: 'Tỷ lệ kích thước chữ toàn cục', type: 'select', options: [{ v: 0.9, l: '90%' }, { v: 1, l: '100% (Mặc định)' }, { v: 1.1, l: '110%' }, { v: 1.25, l: '125%' }, { v: 1.5, l: '150%' }] },
      { cat: 'Appearance', key: 'reducedMotion', label: 'Reduced Motion', desc: 'Đặt mọi transition về 0ms', type: 'switch' },
      { cat: 'Editor', key: 'editorTabSize', label: 'Tab Size', desc: 'Số khoảng trắng thụt lề trong Editor', type: 'select', options: [{ v: 2, l: '2 spaces' }, { v: 4, l: '4 spaces' }] },
      { cat: 'Editor', key: 'editorWordWrap', label: 'Word Wrap', desc: 'Tự động xuống dòng trong Editor', type: 'switch' },
      { cat: 'Agent', key: 'autoCheckpoint', label: 'Auto Checkpoint', desc: 'Tự lưu checkpoint trước khi sửa file hoặc failover', type: 'switch' },
      { cat: 'Agent', key: 'collapseOutputByDefault', label: 'Collapse Reasoning & Output', desc: 'Thu gọn mặc định tool output và reasoning', type: 'switch' },
      { cat: 'Model Routing', key: 'routingMode', label: 'Default Routing Mode', desc: 'Chiến lược chọn model tự động', type: 'select', options: [{ v: 'Auto', l: 'Auto' }, { v: 'Fast', l: 'Fast' }, { v: 'Max Coding', l: 'Max Coding' }, { v: 'Eco', l: 'Eco' }] },
      { cat: 'Model Routing', key: 'zeroCostLock', label: 'Zero Cost Lock', desc: 'Chặn model trả phí khỏi auto-select và manual select', type: 'switch' },
      { cat: 'Model Routing', key: 'autoFailover', label: 'Automatic Failover', desc: 'Tự chuyển provider khi gặp 429 hoặc timeout', type: 'switch' },
      { cat: 'Token Optimization', key: 'compactContext', label: 'Compact Context', desc: 'Ưu tiên tóm tắt diff và metadata để giảm token', type: 'switch' },
      { cat: 'Token Optimization', key: 'maxContextPct', label: 'Ngưỡng cảnh báo Context (%)', desc: 'Cảnh báo khi vượt ngưỡng context window', type: 'select', options: [{ v: 70, l: '70%' }, { v: 80, l: '80%' }, { v: 90, l: '90%' }] },
      { cat: 'Providers', key: 'providerTimeoutSec', label: 'Provider Timeout', desc: 'Thời gian chờ trước khi kích hoạt failover', type: 'select', options: [{ v: 15, l: '15s' }, { v: 30, l: '30s' }, { v: 60, l: '60s' }] },
      { cat: 'Skills & MCP', key: 'onDemandMcpLoading', label: 'On-demand MCP Loading', desc: 'Chỉ nạp MCP tool schema khi cần sử dụng', type: 'switch' },
      { cat: 'Performance', key: 'sequentialQueue', label: 'Sequential Task Execution', desc: 'Tối đa 1 task Running tại một thời điểm', type: 'switch' },
      { cat: 'Performance', key: 'maxTimelineSteps', label: 'Max Timeline Steps', desc: 'Giới hạn số bước giữ trong bộ nhớ UI', type: 'select', options: [{ v: 25, l: '25 steps' }, { v: 50, l: '50 steps' }, { v: 100, l: '100 steps' }] }
    ];

    items = items.concat([
      { cat: 'Editor', key: 'editorFontFamily', label: 'Editor Font', desc: 'JetBrains Mono, Cascadia Code or Consolas', type: 'select', options: [{ v: 'JetBrains Mono', l: 'JetBrains Mono' }, { v: 'Cascadia Code', l: 'Cascadia Code' }, { v: 'Consolas', l: 'Consolas' }] },
      { cat: 'Editor', key: 'editorFontSize', label: 'Editor Font Size', desc: 'Synthetic code font size', type: 'select', options: [{ v: 12, l: '12px' }, { v: 13.5, l: '13.5px' }, { v: 15, l: '15px' }, { v: 16, l: '16px' }] },
      { cat: 'Editor', key: 'editorLineHeight', label: 'Line Height', desc: 'Synthetic code line height', type: 'select', options: [{ v: 20, l: '20px' }, { v: 22, l: '22px' }, { v: 24, l: '24px' }] },
      { cat: 'Editor', key: 'editorLineNumbers', label: 'Line Numbers', desc: 'Absolute, relative or off', type: 'select', options: [{ v: 'absolute', l: 'Absolute' }, { v: 'relative', l: 'Relative' }, { v: 'off', l: 'Off' }] },
      { cat: 'Editor', key: 'editorActiveLine', label: 'Active Line Highlight', desc: 'Highlight the current line', type: 'switch' },
      { cat: 'Editor', key: 'editorRainbowIndent', label: 'Rainbow Indent Guides', desc: 'Show nested indentation guides', type: 'switch' },
      { cat: 'Editor', key: 'editorBracketMatching', label: 'Bracket Matching', desc: 'Highlight matching and unmatched brackets', type: 'switch' },
      { cat: 'Editor', key: 'editorColorDecorators', label: 'Color Decorators', desc: 'Show validated color swatches', type: 'select', options: [{ v: 'swatches', l: 'Swatches' }, { v: 'off', l: 'Off' }] },
      { cat: 'Editor', key: 'editorFolding', label: 'Code Folding', desc: 'Toggle bounded synthetic fold presentation', type: 'switch' },
      { cat: 'Editor', key: 'editorBreadcrumbs', label: 'Breadcrumbs', desc: 'Show path and detected symbol', type: 'switch' },
      { cat: 'Editor', key: 'editorGitGutter', label: 'Git Gutter', desc: 'Show synthetic Git and diagnostic markers', type: 'switch' },
      { cat: 'Editor', key: 'editorInlineBlame', label: 'Inline Blame', desc: 'Native-only until Git source is wired', type: 'switch' },
      { cat: 'Editor', key: 'editorRenderWhitespace', label: 'Render Whitespace', desc: 'Native-only presentation setting in preview', type: 'switch' }
    ]);
    var q = state.settingsQuery.trim().toLowerCase();
    var filtered = items.filter(function (it) {
      if (q) return (it.cat + ' ' + it.label + ' ' + it.desc).toLowerCase().indexOf(q) !== -1;
      return it.cat === state.settingsCategory;
    });

    var navHtml = categories.map(function (cat) {
      var active = !q && state.settingsCategory === cat;
      return '<button type="button" class="split-item' + (active ? ' is-active' : '') + '" data-action="settings-cat" data-id="' + C.esc(cat) + '"><span>' + C.esc(cat) + '</span></button>';
    }).join('');

    var rightHtml = '';
    if (!q && state.settingsCategory === 'Notifications') {
      var notificationSettings = state.layout.notifications || { items: [], dnd: false, historyOpen: false };
      rightHtml = '<div class="card card-flush notification-settings-card"><div class="setting-row"><div><div style="font-weight:500">Notification Center</div><div class="text-muted" style="font-size:var(--text-metadata)">Unread ' + notificationSettings.items.length + ' · history remains persistent</div></div><button type="button" class="btn btn-compact" data-action="toggle-notification-history">Open history</button></div><div class="setting-row"><div><div style="font-weight:500">Do Not Disturb</div><div class="text-muted" style="font-size:var(--text-metadata)">Suppress transient toasts while preserving history</div></div><button type="button" class="btn btn-compact ' + (notificationSettings.dnd ? 'btn-primary' : '') + '" data-action="toggle-dnd" aria-pressed="' + notificationSettings.dnd + '">' + (notificationSettings.dnd ? 'DND: On' : 'DND: Off') + '</button></div></div>';
    } else if (!q && state.settingsCategory === 'Keybindings') {
      rightHtml =
        '<div class="table-wrap"><table class="data-table"><thead><tr><th>Phím tắt</th><th>Hành động</th></tr></thead><tbody>' +
          '<tr><td class="mono">Ctrl+K / Ctrl+Shift+P</td><td>Mở Command Palette</td></tr>' +
          '<tr><td class="mono">Ctrl+B</td><td>Collapse / Restore Sidebar</td></tr>' +
          '<tr><td class="mono">Ctrl+Shift+A</td><td>Collapse / Restore Agent Panel</td></tr>' +
          '<tr><td class="mono">Ctrl+`</td><td>Collapse / Restore Bottom Terminal</td></tr>' +
          '<tr><td class="mono">F6 / Shift+F6</td><td>Chuyển focus giữa các vùng chính</td></tr>' +
          '<tr><td class="mono">Alt+↑ / Alt+↓</td><td>Sắp xếp lại task Queued đang chọn</td></tr>' +
        '</tbody></table></div>';
    } else if (!filtered.length) {
      rightHtml = '<div class="empty-state"><div>Không tìm thấy cài đặt khớp từ khóa</div><button type="button" class="btn btn-compact" data-action="settings-clear-search">Xóa tìm kiếm</button></div>';
    } else {
      rightHtml = '<div class="card card-flush">' + filtered.map(function (it) {
        var control = '';
        if (it.type === 'switch') {
          control = C.switchControl('set-' + it.key, !!s[it.key], it.label, it.key === 'zeroCostLock' ? 'success' : 'default', false);
        } else {
          control = '<select class="select" data-action="setting-select" data-key="' + C.esc(it.key) + '" aria-label="' + C.esc(it.label) + '">' +
            it.options.map(function (op) {
              return '<option value="' + C.esc(op.v) + '"' + (String(s[it.key]) === String(op.v) ? ' selected' : '') + '>' + C.esc(op.l) + '</option>';
            }).join('') +
          '</select>';
        }
        return (
          '<div class="setting-row">' +
            '<div><div style="font-weight:500">' + C.esc(it.label) + '</div><div class="text-muted" style="font-size:var(--text-metadata)">' + C.esc(it.desc) + ' · ' + C.esc(it.cat) + '</div></div>' +
            '<div>' + control + '</div>' +
          '</div>'
        );
      }).join('') + '</div>';
    }

    return (
      '<div class="view-scroll">' +
        '<div class="view-header">' +
          '<div>' +
            '<h1 class="view-title">Settings</h1>' +
            '<p class="view-subtitle">Cấu hình giao diện, định tuyến model, hiệu năng và phím tắt</p>' +
          '</div>' +
          '<div class="toolbar">' +
            '<input type="search" class="input" id="settings-search-input" data-focus-id="settings-search-input" placeholder="Tìm cài đặt..." value="' + C.esc(state.settingsQuery) + '" data-action="settings-search" aria-label="Tìm cài đặt">' +
            '<button type="button" class="btn" data-action="restore-settings">Restore Defaults</button>' +
            '<button type="button" class="btn btn-danger" data-action="reset-prototype">Reset Prototype Data</button>' +
          '</div>' +
        '</div>' +
        '<div class="split-layout">' +
          '<div class="split-list">' + navHtml + '</div>' +
          '<div>' + rightHtml + '</div>' +
        '</div>' +
      '</div>'
    );
  }

  return {
    renderTaskWorkspace: renderTaskWorkspace,
    renderProviders: renderProviders,
    renderSkillsAndMcp: renderSkillsAndMcp,
    renderSettings: renderSettings
  };
})();
