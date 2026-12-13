window.Orbit = window.Orbit || {};

window.Orbit.Enhancements = (function () {
  var Store = window.Orbit.Store;
  var Components = window.Orbit.Components;
  var notificationTimers = {};
  var notificationDeadlines = {};
  var draftTimer = null;
  var lastSnapshot = null;
  var renderedModelMode = null;
  var workspacePresets = {
    Coding: { sidebarOpen: true, bottomOpen: true, agentOpen: true },
    Agent: { sidebarOpen: false, bottomOpen: false, agentOpen: true },
    Management: { sidebarOpen: false, bottomOpen: false, agentOpen: false },
    Focus: { sidebarOpen: false, bottomOpen: false, agentOpen: false }
  };
  var languageMap = {
    vi: {
      'Main Editor': 'Trình soạn thảo',
      'Agent Workspace': 'Workspace Agent',
      'Task Workspace': 'Workspace Task',
      'Model Intelligence': 'Thông tin Model',
      'AI Observatory': 'Đài quan sát AI',
      'Welcome & Projects': 'Chào mừng & Dự án',
      'Provider Manager': 'Quản lý Provider',
      'Settings': 'Cài đặt',
      'Explorer': 'Trình khám phá',
      'Notifications': 'Thông báo',
      'Notification history': 'Lịch sử thông báo',
      'DND: On': 'Không làm phiền: Bật',
      'DND: Off': 'Không làm phiền: Tắt',
      'Success': 'Thành công',
      'Warning': 'Cảnh báo',
      'Error': 'Lỗi',
      'Info': 'Thông tin',
      'Action required': 'Cần xử lý',
      'Open Agent': 'Mở Agent',
      'Open Provider': 'Mở Provider',
      'Compact': 'Gọn',
      'Detailed': 'Chi tiết',
      'Auto Select': 'Tự chọn',
      'Refresh Ranking': 'Làm mới xếp hạng',
      'List View': 'Danh sách',
      'Create Task': 'Tạo Task',
      'Pause Queue': 'Tạm dừng Queue',
      'Resume Queue': 'Tiếp tục Queue',
      'More task actions': 'Thao tác Task khác',
      'Problems': 'Vấn đề',
      'Git Status': 'Trạng thái Git',
      'Open Folder': 'Mở thư mục',
      'Open Workspace': 'Mở Workspace',
      'Restore Last Workspace': 'Khôi phục Workspace gần nhất',
      'Add Provider': 'Thêm Provider',
      'Test Connection (Mock)': 'Kiểm tra kết nối (Mock)',
      'Run Prompt': 'Chạy Prompt',
      'Add to Queue': 'Thêm vào Queue',
      'Restore Checkpoint': 'Khôi phục Checkpoint',
      'Pause': 'Tạm dừng',
      'Resume': 'Tiếp tục',
      'Stop': 'Dừng',
      'Approve': 'Phê duyệt',
      'Reject': 'Từ chối',
      'Retry': 'Thử lại',
      'Cancel': 'Hủy',
      'Edit': 'Sửa',
      'Start': 'Bắt đầu',
      'Queue': 'Xếp hàng',
      'Appearance': 'Hiển thị',
      'Model Routing': 'Định tuyến Model',
      'Token Optimization': 'Tối ưu Token',
      'Performance': 'Hiệu năng',
      'Keybindings': 'Phím tắt',
      'All Providers': 'Tất cả Provider',
      'Select': 'Chọn',
      'Active': 'Đang dùng',
      'Model': 'Model',
      'Score': 'Điểm',
      'Source / Updated': 'Nguồn / Cập nhật',
      'Trust': 'Độ tin cậy',
      'Speed': 'Tốc độ',
      'Quota': 'Quota',
      'Tools': 'Công cụ',
      'Availability': 'Khả dụng',
      'Eligibility': 'Điều kiện dùng',
      'Language': 'Ngôn ngữ',
      'English': 'English',
      'Vietnamese': 'Tiếng Việt',
      'Enable Orb': 'Bật Orb',
      'Animation': 'Hoạt ảnh',
      'Size': 'Kích thước',
      'Small': 'Nhỏ',
      'Medium': 'Vừa',
      'Large': 'Lớn'
    },
    en: {
      'Trình soạn thảo': 'Main Editor',
      'Workspace Agent': 'Agent Workspace',
      'Workspace Task': 'Task Workspace',
      'Thông tin Model': 'Model Intelligence',
      'Đài quan sát AI': 'AI Observatory',
      'Chào mừng & Dự án': 'Welcome & Projects',
      'Quản lý Provider': 'Provider Manager',
      'Cài đặt': 'Settings',
      'Trình khám phá': 'Explorer',
      'Thông báo': 'Notifications',
      'Lịch sử thông báo': 'Notification history',
      'Không làm phiền: Bật': 'DND: On',
      'Không làm phiền: Tắt': 'DND: Off',
      'Thành công': 'Success',
      'Cảnh báo': 'Warning',
      'Lỗi': 'Error',
      'Thông tin': 'Info',
      'Cần xử lý': 'Action required',
      'Mở Agent': 'Open Agent',
      'Mở Provider': 'Open Provider',
      'Gọn': 'Compact',
      'Chi tiết': 'Detailed',
      'Tự chọn': 'Auto Select',
      'Làm mới xếp hạng': 'Refresh Ranking',
      'Danh sách': 'List View',
      'Tạo Task': 'Create Task',
      'Tạm dừng Queue': 'Pause Queue',
      'Tiếp tục Queue': 'Resume Queue',
      'Thao tác Task khác': 'More task actions',
      'Vấn đề': 'Problems',
      'Trạng thái Git': 'Git Status',
      'Mở thư mục': 'Open Folder',
      'Mở Workspace': 'Open Workspace',
      'Khôi phục Workspace gần nhất': 'Restore Last Workspace',
      'Thêm Provider': 'Add Provider',
      'Kiểm tra kết nối (Mock)': 'Test Connection (Mock)',
      'Chạy Prompt': 'Run Prompt',
      'Thêm vào Queue': 'Add to Queue',
      'Khôi phục Checkpoint': 'Restore Checkpoint',
      'Tạm dừng': 'Pause',
      'Tiếp tục': 'Resume',
      'Dừng': 'Stop',
      'Phê duyệt': 'Approve',
      'Từ chối': 'Reject',
      'Thử lại': 'Retry',
      'Hủy': 'Cancel',
      'Sửa': 'Edit',
      'Bắt đầu': 'Start',
      'Xếp hàng': 'Queue',
      'Hiển thị': 'Appearance',
      'Định tuyến Model': 'Model Routing',
      'Tối ưu Token': 'Token Optimization',
      'Hiệu năng': 'Performance',
      'Phím tắt': 'Keybindings',
      'Tất cả Provider': 'All Providers',
      'Chọn': 'Select',
      'Đang dùng': 'Active',
      'Điểm': 'Score',
      'Nguồn / Cập nhật': 'Source / Updated',
      'Độ tin cậy': 'Trust',
      'Tốc độ': 'Speed',
      'Công cụ': 'Tools',
      'Khả dụng': 'Availability',
      'Điều kiện dùng': 'Eligibility',
      'Ngôn ngữ': 'Language',
      'Bật Orb': 'Enable Orb',
      'Hoạt ảnh': 'Animation',
      'Kích thước': 'Size',
      'Nhỏ': 'Small',
      'Vừa': 'Medium',
      'Lớn': 'Large',
      'Tiếng Việt': 'Vietnamese'
    }
  };

  function state() {
    return Store.getState();
  }

  function ensureState() {
    var st = state();
    st.layout = st.layout || {};
    if (!st.layout.workspaceMode) st.layout.workspaceMode = 'Coding';
    if (!st.layout.workspaceLayouts || typeof st.layout.workspaceLayouts !== 'object') st.layout.workspaceLayouts = {};
    if (typeof st.layout.agentPinned !== 'boolean') st.layout.agentPinned = false;
    if (typeof st.layout.activityBarExpanded !== 'boolean') st.layout.activityBarExpanded = false;
    if (!st.layout.notifications || typeof st.layout.notifications !== 'object') st.layout.notifications = { items: [], dnd: false, historyOpen: false };
    if (!Array.isArray(st.layout.notifications.items)) st.layout.notifications.items = [];
    if (typeof st.layout.notifications.dnd !== 'boolean') st.layout.notifications.dnd = false;
    if (typeof st.layout.notifications.historyOpen !== 'boolean') st.layout.notifications.historyOpen = false;
    if (typeof st.layout.modelDisplayMode !== 'string') st.layout.modelDisplayMode = 'compact';
    if (typeof st.layout.agentPromptDraft !== 'string') st.layout.agentPromptDraft = '';
    if (!st.layout.agentPromptDrafts || typeof st.layout.agentPromptDrafts !== 'object') st.layout.agentPromptDrafts = {};
    if (!Array.isArray(st.layout.recentCommands)) st.layout.recentCommands = [];
    if (typeof st.settings.petEnabled !== 'boolean') st.settings.petEnabled = true;
    if (!st.settings.petSize) st.settings.petSize = 'small';
    if (typeof st.settings.petAnimation !== 'boolean') st.settings.petAnimation = true;
    if (st.settings.language !== 'en' && st.settings.language !== 'vi') st.settings.language = 'vi';
  }

  function commit(reason) {
    Store.notify(reason || 'enhancement');
  }

  function notificationState() {
    ensureState();
    return state().layout.notifications;
  }

  function pushNotification(message, tone, options) {
    var ns = notificationState();
    options = options || {};
    var key = options.dedupeKey || (tone + ':' + message);
    var duplicate = ns.items.find(function (item) { return item.dedupeKey === key; });
    if (duplicate) {
      duplicate.createdAt = Date.now();
      duplicate.count = (duplicate.count || 1) + 1;
      delete notificationDeadlines[duplicate.id];
    } else {
      ns.items.unshift({
        id: 'notice-' + Date.now() + '-' + Math.random().toString(16).slice(2),
        message: message,
        tone: tone || 'info',
        actionLabel: options.actionLabel || '',
        action: options.action || '',
        persistent: !!options.persistent,
        dedupeKey: key,
        count: 1,
        createdAt: Date.now()
      });
    }
    ns.items = ns.items.slice(0, 40);
    commit('notification');
  }

  function dismissNotification(id) {
    var ns = notificationState();
    if (notificationTimers[id]) clearTimeout(notificationTimers[id]);
    delete notificationTimers[id];
    delete notificationDeadlines[id];
    ns.items = ns.items.filter(function (item) { return item.id !== id; });
    commit('notification');
  }

  function setWorkspaceMode(mode) {
    ensureState();
    var st = state();
    if (!workspacePresets[mode]) return;
    var projectKey = st.activeProjectId || 'no-workspace';
    var oldMode = st.layout.workspaceMode;
    st.layout.workspaceLayouts[projectKey + ':' + oldMode] = {
      sidebarOpen: st.layout.sidebarOpen,
      sidebarWidth: st.layout.sidebarWidth,
      agentOpen: st.layout.agentOpen,
      agentWidth: st.layout.agentWidth,
      agentPinned: st.layout.agentPinned,
      bottomOpen: st.layout.bottomOpen,
      bottomHeight: st.layout.bottomHeight
    };
    st.layout.workspaceMode = mode;
    var saved = st.layout.workspaceLayouts[projectKey + ':' + mode];
    if (saved) {
      Object.keys(saved).forEach(function (key) { st.layout[key] = saved[key]; });
    } else {
      Object.keys(workspacePresets[mode]).forEach(function (key) { st.layout[key] = workspacePresets[mode][key]; });
      if (mode === 'Management') st.layout.agentPinned = false;
    }
    pushNotification('Đã chuyển sang workspace ' + mode + '.', 'info', { dedupeKey: 'workspace:' + mode });
  }

  function toggleActivityBar() {
    var st = state();
    st.layout.activityBarExpanded = !st.layout.activityBarExpanded;
    commit('layout');
  }

  function snapshot(st) {
    return {
      tasks: st.tasks.map(function (task) { return task.id + ':' + task.state; }).join('|'),
      failover: st.failoverStatusText,
      providers: st.providers.map(function (provider) { return provider.id + ':' + provider.status + ':' + provider.enabled; }).join('|'),
      sessions: st.sessions.map(function (session) { return session.id + ':' + session.status; }).join('|'),
      settings: [st.settings.reducedMotion, st.settings.zeroCostLock, st.settings.petEnabled].join('|')
    };
  }

  function syncEvents(st, reason) {
    var current = snapshot(st);
    if (!lastSnapshot) {
      lastSnapshot = current;
      return;
    }
    if (reason !== 'notification') {
      if (current.failover !== lastSnapshot.failover && current.failover) {
        pushNotification(current.failover, current.failover.indexOf('Thất bại') !== -1 ? 'error' : 'info', { dedupeKey: 'failover:' + current.failover, persistent: current.failover.indexOf('Thất bại') !== -1 });
      }
      if (current.tasks !== lastSnapshot.tasks) {
        var completed = st.tasks.find(function (task) { return task.state === 'Done' && lastSnapshot.tasks.indexOf(task.id + ':Done') === -1; });
        if (completed) pushNotification('Task ' + completed.id + ' đã hoàn tất.', 'success', { dedupeKey: 'task-done:' + completed.id });
      }
      if (current.providers !== lastSnapshot.providers && reason === 'provider') {
        var providerError = st.providers.find(function (provider) { return provider.status === 'Error'; });
        pushNotification(providerError ? 'Provider ' + providerError.name + ' đang báo lỗi.' : 'Trạng thái provider đã được cập nhật.', providerError ? 'error' : 'info', { dedupeKey: providerError ? 'provider-error:' + providerError.id : 'provider-update', persistent: !!providerError, actionLabel: providerError ? 'Open Provider' : '', action: providerError ? 'providers' : '' });
      }
      if (current.sessions !== lastSnapshot.sessions) {
        var approvalSession = st.sessions.find(function (session) { return session.status === 'Waiting approval' || (session.steps || []).some(function (step) { return step.state === 'Waiting approval'; }); });
        if (approvalSession) pushNotification('Agent cần phê duyệt trước khi tiếp tục.', 'action', { dedupeKey: 'approval:' + approvalSession.id, persistent: true, actionLabel: 'Open Agent', action: 'agent' });
      }
      if (current.settings !== lastSnapshot.settings && reason === 'settings') {
        pushNotification('Cài đặt đã được lưu cục bộ.', 'success', { dedupeKey: 'settings-saved' });
      }
    }
    lastSnapshot = current;
  }

  function notificationToneClass(tone) {
    return tone === 'success' ? 'notice-success' : tone === 'warning' ? 'notice-warning' : tone === 'action' ? 'notice-action' : tone === 'error' ? 'notice-error' : 'notice-info';
  }

  function renderNotifications() {
    var st = state();
    var ns = notificationState();
    var layer = document.querySelector('.notification-layer');
    if (!layer) {
      layer = document.createElement('section');
      layer.className = 'notification-layer';
      layer.setAttribute('aria-label', 'Notification Center');
      document.getElementById('app').appendChild(layer);
    }
    var visible = ns.items.filter(function (item) { return item.persistent || Date.now() - item.createdAt < 5000; }).slice(0, 3);
    visible.forEach(function (item) {
      if (!item.persistent && !notificationTimers[item.id]) {
        if (!notificationDeadlines[item.id]) notificationDeadlines[item.id] = item.createdAt + 5000;
        notificationTimers[item.id] = setTimeout(function () { dismissNotification(item.id); }, Math.max(100, notificationDeadlines[item.id] - Date.now()));
      }
    });
    var history = ns.historyOpen
      ? '<div class="notification-history"><div class="notification-history-head"><strong>Notification history</strong><button type="button" class="icon-btn" data-action="clear-notifications" aria-label="Xóa lịch sử thông báo">×</button></div>' +
        (ns.items.length ? ns.items.slice(0, 12).map(function (item) { return '<div class="notification-history-row"><span class="notice-dot ' + notificationToneClass(item.tone) + '"></span><span class="wrap-path">' + Components.esc(item.message) + '</span><span class="text-muted nowrap">' + (item.count > 1 ? '×' + item.count : '') + '</span></div>'; }).join('') : '<div class="text-muted">Chưa có thông báo.</div>') +
        '</div>' : '';
    layer.innerHTML =
      '<div class="notification-toolbar"><button type="button" class="btn btn-compact" data-action="toggle-notification-history" aria-expanded="' + ns.historyOpen + '">Thông báo' + (ns.items.length ? ' · ' + ns.items.length : '') + '</button><button type="button" class="btn btn-compact btn-ghost" data-action="toggle-dnd" aria-pressed="' + ns.dnd + '">' + (ns.dnd ? 'DND: On' : 'DND: Off') + '</button></div>' +
      (ns.dnd ? '<div class="notification-dnd text-muted">Do Not Disturb đang bật</div>' : '') +
      '<div class="notification-stack">' + (ns.dnd ? '' : visible.map(function (item) {
        return '<article class="notification-toast ' + notificationToneClass(item.tone) + '" role="status" aria-live="' + (item.tone === 'error' || item.tone === 'warning' || item.tone === 'action' ? 'assertive' : 'polite') + '"><div class="notification-content"><strong>' + Components.esc(item.tone === 'success' ? 'Success' : item.tone === 'warning' ? 'Warning' : item.tone === 'action' ? 'Action required' : item.tone === 'error' ? 'Error' : 'Info') + '</strong><span class="wrap-path">' + Components.esc(item.message) + '</span>' + (item.count > 1 ? '<span class="text-muted">×' + item.count + '</span>' : '') + (item.actionLabel ? '<button type="button" class="btn btn-compact" data-action="notification-action" data-target="' + Components.esc(item.action) + '">' + Components.esc(item.actionLabel) + '</button>' : '') + '</div><button type="button" class="icon-btn" data-action="dismiss-notification" data-id="' + Components.esc(item.id) + '" aria-label="Đóng thông báo">×</button></article>';
      }).join('')) + '</div>' + history;
    var floatingToolbar = layer.querySelector('.notification-toolbar');
    if (floatingToolbar) floatingToolbar.remove();
    var floatingDnd = layer.querySelector('.notification-dnd');
    if (floatingDnd) floatingDnd.remove();
    Array.prototype.forEach.call(layer.querySelectorAll('.notification-toast'), function (toast) {
      var closeButton = toast.querySelector('[data-action="dismiss-notification"]');
      var id = closeButton.getAttribute('data-id');
      var pause = function () {
        if (notificationTimers[id]) {
          clearTimeout(notificationTimers[id]);
          delete notificationTimers[id];
        }
      };
      toast.addEventListener('mouseenter', pause);
      toast.addEventListener('focusin', pause);
      toast.addEventListener('mouseleave', function () {
        var item = ns.items.find(function (entry) { return entry.id === id; });
        if (item && !item.persistent && !notificationTimers[id]) notificationTimers[id] = setTimeout(function () { dismissNotification(id); }, Math.max(100, (notificationDeadlines[id] || Date.now() + 5000) - Date.now()));
      });
    });
  }

  function orbStatus(st) {
    if (document.hidden) return { label: 'Sleep', tone: 'neutral', icon: '·' };
    if (st.failoverRunning) return { label: 'Switching model', tone: 'info', icon: '↻' };
    var session = st.sessions.find(function (item) { return item.id === st.activeSessionId; });
    var waitingApproval = session && session.steps && session.steps.some(function (step) { return step.state === 'Waiting approval'; });
    if (session && (session.status === 'Waiting approval' || waitingApproval)) return { label: 'Waiting approval', tone: 'warning', icon: '!' };
    if (session && session.status === 'Rate limited') return { label: 'Rate limited', tone: 'error', icon: '×' };
    if (session && session.status === 'Failed') return { label: 'Error', tone: 'error', icon: '×' };
    if (session && ['Planning', 'Reading files', 'Editing files', 'Running tools', 'Testing', 'Restoring checkpoint'].indexOf(session.status) !== -1) return { label: 'Working', tone: 'info', icon: '•' };
    if (session && session.status === 'Completed') return { label: 'Success', tone: 'success', icon: '✓' };
    if (st.toast && st.toast.tone === 'success') return { label: 'Success', tone: 'success', icon: '✓' };
    return { label: 'Idle', tone: 'neutral', icon: '·' };
  }

  var orbAssets = {
    idle: 'assets/orb/orb_robot.gif',
    working: 'assets/orb/orb_robot.gif',
    approval: 'assets/orb/orb_robot.gif',
    rateLimited: 'assets/orb/orb_robot.gif',
    error: 'assets/orb/orb_robot.gif',
    success: 'assets/orb/orb_robot.gif',
    sleep: 'assets/orb/orb_robot.gif',
    switching: 'assets/orb/orb_robot.gif'
  };

  function orbVisualStatus(st) {
    if (document.hidden) return { key: 'sleep', label: 'Sleep', tone: 'neutral' };
    if (st.failoverRunning) return { key: 'switching', label: 'Switching model', tone: 'info' };
    var session = st.sessions.find(function (item) { return item.id === st.activeSessionId; });
    var waitingApproval = session && session.steps && session.steps.some(function (step) { return step.state === 'Waiting approval'; });
    if (session && (session.status === 'Waiting approval' || waitingApproval)) return { key: 'approval', label: 'Waiting approval', tone: 'warning' };
    if (session && session.status === 'Rate limited') return { key: 'rateLimited', label: 'Rate limited', tone: 'error' };
    if (session && session.status === 'Failed') return { key: 'error', label: 'Error', tone: 'error' };
    if (session && ['Planning', 'Reading files', 'Editing files', 'Running tools', 'Testing', 'Restoring checkpoint'].indexOf(session.status) !== -1) return { key: 'working', label: 'Working', tone: 'info' };
    if (session && session.status === 'Completed') return { key: 'success', label: 'Success', tone: 'success' };
    if (st.toast && st.toast.tone === 'success') return { key: 'success', label: 'Success', tone: 'success' };
    return { key: 'idle', label: 'Idle', tone: 'neutral' };
  }

  function renderOrb() {
    var st = state();
    var orb = document.querySelector('.orb-companion');
    if (!st.settings.petEnabled || (st.activeView !== 'welcome' && !st.layout.agentOpen && !st.layout.agentPinned)) {
      if (orb) orb.remove();
      return;
    }
    var orbHost = document.querySelector('.agent-companion-row') || document.querySelector('.agent-panel:not(.is-collapsed)') || document.getElementById('app');
    if (!orb) {
      orb = document.createElement('div');
      orb.className = 'orb-companion';
    }
    if (orb.parentNode !== orbHost) orbHost.appendChild(orb);
    var status = orbVisualStatus(st);
    var animated = st.settings.petAnimation && !st.settings.reducedMotion && !document.hidden;
    orb.className = 'orb-companion orb-' + status.tone + (animated ? ' orb-animated' : ' orb-static');
    orb.setAttribute('aria-label', 'Orb: ' + status.label);
    orb.innerHTML = '<div class="orb-robot" aria-hidden="true"><span class="orb-antenna"></span><span class="orb-face"><i></i><i></i></span><span class="orb-body"></span></div><div class="orb-label">Orb · ' + Components.esc(status.label) + '</div>';
    orb.innerHTML = '<span class="orb-asset" aria-hidden="true"><img class="orb-mascot" src="' + (orbAssets[status.key] || orbAssets.idle) + '" alt=""></span><span class="orb-fallback" aria-hidden="true"></span><div class="orb-status-text">' + Components.esc(status.label) + '</div>';
    var mascot = orb.querySelector('.orb-mascot');
    if (mascot) mascot.addEventListener('error', function () { orb.classList.add('orb-asset-fallback'); mascot.hidden = true; });
    orb.style.setProperty('--orb-size', st.settings.petSize === 'large' ? '64px' : st.settings.petSize === 'medium' ? '52px' : '42px');
    orb.style.removeProperty('position');
    orb.style.removeProperty('top');
    orb.style.removeProperty('right');
    orb.style.removeProperty('bottom');
  }

  function renderPetSettings() {
    var st = state();
    if (st.activeView !== 'settings') return;
    var host = document.querySelector('.view-scroll');
    if (!host || host.querySelector('.orb-settings-card')) return;
    var card = document.createElement('div');
    card.className = 'card orb-settings-card';
    card.innerHTML = '<div class="section-title">Orbit Companion · Orb</div><div class="text-muted" style="margin-top:4px">Trạng thái minh họa từ application events, không gọi LLM hoặc API.</div><div class="orb-settings-grid"><label>Enable Orb <input type="checkbox" data-action="pet-setting" data-key="petEnabled"' + (st.settings.petEnabled ? ' checked' : '') + '></label><label>Animation <input type="checkbox" data-action="pet-setting" data-key="petAnimation"' + (st.settings.petAnimation ? ' checked' : '') + '></label><label>Size <select class="select select-compact" data-action="pet-setting" data-key="petSize"><option value="small"' + (st.settings.petSize === 'small' ? ' selected' : '') + '>Small</option><option value="medium"' + (st.settings.petSize === 'medium' ? ' selected' : '') + '>Medium</option><option value="large"' + (st.settings.petSize === 'large' ? ' selected' : '') + '>Large</option></select></label><span class="text-muted">Reduced Motion dùng static fallback.</span></div>';
    host.appendChild(card);
  }

  function renderLanguageSettings() {
    var st = state();
    if (st.activeView !== 'settings') return;
    var host = document.querySelector('.view-scroll');
    if (!host || host.querySelector('.language-settings-card')) return;
    var card = document.createElement('div');
    card.className = 'card language-settings-card';
    card.innerHTML = '<div class="section-title">Language</div><div class="text-muted" style="margin-top:4px">UI labels only; technical identifiers, model names and source code remain unchanged.</div><label class="language-setting-control"><span>Language</span><select class="select select-compact" data-action="language-select" aria-label="Language"><option value="vi"' + (st.settings.language === 'vi' ? ' selected' : '') + '>Tiếng Việt</option><option value="en"' + (st.settings.language === 'en' ? ' selected' : '') + '>English</option></select></label>';
    var anchor = host.querySelector('.split-layout');
    if (anchor) host.insertBefore(card, anchor);
    else host.appendChild(card);
  }

  function applyLanguage() {
    var st = state();
    var language = st.settings.language === 'en' ? 'en' : 'vi';
    document.documentElement.lang = language;
    var root = document.getElementById('app');
    if (!root) return;
    var walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, null);
    var nodes = [];
    var node;
    while ((node = walker.nextNode())) nodes.push(node);
    nodes.forEach(function (textNode) {
      var parent = textNode.parentElement;
      if (!parent || parent.closest('.editor-pane, .bottom-content, .code-content, .mono, pre, textarea, input, select')) return;
      var raw = textNode.nodeValue;
      var trimmed = raw.trim();
      if (!trimmed || !languageMap[language][trimmed]) return;
      textNode.nodeValue = raw.replace(trimmed, languageMap[language][trimmed]);
    });
    Array.prototype.forEach.call(root.querySelectorAll('[aria-label], [title], [placeholder]'), function (element) {
      ['aria-label', 'title', 'placeholder'].forEach(function (attribute) {
        var value = element.getAttribute(attribute);
        if (value && languageMap[language][value]) element.setAttribute(attribute, languageMap[language][value]);
      });
    });
  }

  function updateModelMode() {
    var st = state();
    if (st.activeView !== 'models') return;
    var header = document.querySelector('.view-header .toolbar');
    if (header && !header.querySelector('.model-display-mode')) {
      var control = document.createElement('div');
      control.className = 'segmented model-display-mode';
      control.setAttribute('role', 'group');
      control.setAttribute('aria-label', 'Model table density');
      control.innerHTML = '<button type="button" class="segmented-btn" data-action="model-display-mode" data-id="compact">Compact</button><button type="button" class="segmented-btn" data-action="model-display-mode" data-id="detailed">Detailed</button>';
      header.insertBefore(control, header.firstChild);
    }
    var mode = st.layout.modelDisplayMode || 'compact';
    var control = document.querySelector('.model-display-mode');
    if (control) Array.prototype.forEach.call(control.querySelectorAll('[data-action="model-display-mode"]'), function (button) { button.classList.toggle('is-active', button.getAttribute('data-id') === mode); });
    var table = document.querySelector('.view-scroll .data-table');
    if (!table) return;
    var compactColumns = [0, 1, 2, 5, 7, 11, 12];
    Array.prototype.forEach.call(table.querySelectorAll('tr'), function (row) {
      Array.prototype.forEach.call(row.children, function (cell, index) { cell.style.display = mode === 'compact' && compactColumns.indexOf(index) === -1 ? 'none' : ''; });
    });
    renderedModelMode = mode;
  }

  function openModelDetail(modelId) {
    var st = state();
    var model = st.models.find(function (item) { return item.id === modelId; });
    if (!model) return;
    var provider = Store.getProvider(model.providerId);
    var effective = Store.getModelEffectiveStatus(model);
    Components.openModal({
      title: model.name,
      body: '<div class="detail-grid"><span>Provider</span><strong>' + Components.esc(provider ? provider.name : model.providerId) + '</strong><span>Coding score</span><strong>' + (model.codingScore == null ? '—' : model.codingScore) + '</strong><span>Benchmark source</span><strong>' + Components.esc(model.benchmarkSource || 'Unknown') + '</strong><span>Trust</span><strong>' + Components.esc(model.trust || 'Unknown') + '</strong><span>Availability</span><strong>' + Components.esc(effective.availability) + '</strong><span>Eligibility</span><strong>' + Components.esc(effective.eligible ? 'Eligible' : effective.reason) + '</strong></div><p class="text-muted">Dữ liệu Demo/Mock chỉ dùng cho prototype; routing Zero Cost Lock vẫn áp dụng.</p>',
      footer: '<button type="button" class="btn" data-modal-close="1">Đóng</button>' + (effective.eligible ? '<button type="button" class="btn btn-primary" data-action="select-model-detail" data-id="' + Components.esc(model.id) + '">Select model</button>' : '')
    });
  }

  function onClick(e) {
    var target = e.target && e.target.closest ? e.target.closest('[data-action]') : null;
    if (!target) return;
    var action = target.getAttribute('data-action');
    if (action === 'toggle-agent-pin') { state().layout.agentPinned = !state().layout.agentPinned; commit('layout'); }
    else if (action === 'toggle-activity-expanded') toggleActivityBar();
    else if (action === 'toggle-notification-history') { notificationState().historyOpen = !notificationState().historyOpen; commit('notification'); }
    else if (action === 'toggle-dnd') { notificationState().dnd = !notificationState().dnd; commit('notification'); }
    else if (action === 'dismiss-notification') dismissNotification(target.getAttribute('data-id'));
    else if (action === 'clear-notifications') { Object.keys(notificationTimers).forEach(function (id) { clearTimeout(notificationTimers[id]); delete notificationTimers[id]; delete notificationDeadlines[id]; }); notificationState().items = []; notificationState().historyOpen = false; commit('notification'); }
    else if (action === 'notification-action') { if (target.getAttribute('data-target')) Store.setView(target.getAttribute('data-target')); }
    else if (action === 'model-display-mode') { state().layout.modelDisplayMode = target.getAttribute('data-id'); commit('model-mode'); }
    else if (action === 'select-model-detail') { Store.selectModel(target.getAttribute('data-id'), true); }
    else if (action === 'select-model-row') openModelDetail(target.getAttribute('data-model-id'));
  }

  function onChange(e) {
    var target = e.target;
    if (!target || !target.getAttribute) return;
    if (target.getAttribute('data-action') === 'workspace-mode') setWorkspaceMode(target.value);
    if (target.getAttribute('data-action') === 'pet-setting') Store.updateSetting(target.getAttribute('data-key'), target.type === 'checkbox' ? target.checked : target.value);
    if (target.getAttribute('data-action') === 'language-select') Store.updateSetting('language', target.value);
  }

  function onInput(e) {
    var target = e.target;
    if (!target || target.id !== 'agent-prompt-input') return;
    var activeSessionId = state().activeSessionId;
    state().layout.agentPromptDraft = target.value;
    state().layout.agentPromptDrafts[activeSessionId] = target.value;
    if (draftTimer) clearTimeout(draftTimer);
    draftTimer = setTimeout(function () { commit('draft'); draftTimer = null; }, 300);
  }

  function onKey(e) {
    if (e.target && e.target.id === 'agent-prompt-input' && e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      var form = e.target.closest('form[data-action="agent-submit"]');
      if (form && typeof form.requestSubmit === 'function') form.requestSubmit();
      return;
    }
    var row = e.target && e.target.closest ? e.target.closest('[data-model-id]') : null;
    if (row && (e.key === 'Enter' || e.key === ' ')) {
      e.preventDefault();
      openModelDetail(row.getAttribute('data-model-id'));
    }
  }

  function init() {
    ensureState();
    if (!Store._ui005AgentSessionWrapped) {
      var addAgentSession = Store.addAgentSession;
      Store.addAgentSession = function (prompt, addToQueue) {
        var result = addAgentSession(prompt, addToQueue);
        state().layout.agentPromptDraft = '';
        state().layout.agentPromptDrafts[state().activeSessionId] = '';
        commit('draft');
        return result;
      };
      Store._ui005AgentSessionWrapped = true;
    }
    document.addEventListener('click', onClick);
    document.addEventListener('change', onChange);
    document.addEventListener('input', onInput);
    document.addEventListener('keydown', onKey);
    window.addEventListener('beforeunload', function () {
      if (draftTimer) clearTimeout(draftTimer);
      Object.keys(notificationTimers).forEach(function (id) { clearTimeout(notificationTimers[id]); });
    });
    document.addEventListener('visibilitychange', function () { document.body.classList.toggle('is-document-hidden', document.hidden); renderOrb(); });
    Store.subscribe(function (st, reason) {
      syncEvents(st, reason);
      renderNotifications();
      renderOrb();
      renderLanguageSettings();
      renderPetSettings();
      updateModelMode();
      applyLanguage();
    });
    commit('enhancement');
    syncEvents(state(), 'init');
    renderNotifications();
    renderOrb();
    renderLanguageSettings();
    renderPetSettings();
    updateModelMode();
    applyLanguage();
  }

  return { init: init };
})();

window.Orbit.Enhancements.init();
