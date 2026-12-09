window.Orbit = window.Orbit || {};

window.Orbit.Store = (function () {
  var STORAGE_KEY = 'orbit_ide_proto_v1';
  var listeners = [];
  var failoverTimers = [];

  function clone(obj) {
    return JSON.parse(JSON.stringify(obj));
  }

  function buildInitialState() {
    var md = window.Orbit.MockData;
    return {
      activeView: 'editor',
      activeProjectId: 'proj-orbit',
      projects: clone(md.projects),
      files: clone(md.files),
      expandedFolders: ['dir-src', 'dir-docs'],
      openTabs: ['file-main-rs', 'file-router-rs'],
      activeTabId: 'file-main-rs',
      bottomTab: 'terminal',
      activeTerminalTab: 'shell',
      problems: clone(md.problems),
      terminalLines: clone(md.terminalLines),
      layout: {
        sidebarOpen: true,
        sidebarWidth: 240,
        agentOpen: true,
        agentWidth: 360,
        bottomOpen: true,
        bottomHeight: 190
      },
      providers: clone(md.providers),
      selectedProviderId: 'agnes',
      models: clone(md.models),
      selectedModelId: 'qwen3-coder-groq',
      modelFilter: { query: '', provider: 'all', freeOnly: false, sortBy: 'codingScore', sortDir: 'desc' },
      tasks: clone(md.tasks),
      taskViewMode: 'kanban',
      selectedTaskId: 'T-102',
      queuePaused: false,
      sessions: clone(md.sessions),
      activeSessionId: 'sess-1',
      observatory: clone(md.observatory),
      skillsAndMcp: clone(md.skillsAndMcp),
      selectedSkillId: 'sk-superpowers',
      settings: clone(md.defaultSettings),
      settingsCategory: 'Appearance',
      settingsQuery: '',
      paletteOpen: false,
      paletteQuery: '',
      paletteIndex: 0,
      failoverRunning: false,
      failoverStatusText: 'Sẵn sàng mô phỏng',
      toast: null
    };
  }

  function sanitizeLoadedProviders(savedProviders, defaultProviders) {
    if (!Array.isArray(savedProviders)) return defaultProviders;
    return savedProviders.map(function (p) {
      var copy = clone(p);
      delete copy.apiKey;
      delete copy.secret;
      if (!copy.credentialMask) copy.credentialMask = '••••0000';
      return copy;
    });
  }

  function loadState() {
    var base = buildInitialState();
    var validViews = ['welcome', 'editor', 'agent', 'models', 'observatory', 'tasks', 'providers', 'skills', 'settings'];
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return base;
      var parsed = JSON.parse(raw);
      if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) return base;
      if (validViews.indexOf(parsed.activeView) !== -1) base.activeView = parsed.activeView;
      if (typeof parsed.activeProjectId === 'string' || parsed.activeProjectId === null) base.activeProjectId = parsed.activeProjectId;
      if (parsed.layout && typeof parsed.layout === 'object' && !Array.isArray(parsed.layout)) {
        if (typeof parsed.layout.sidebarOpen === 'boolean') base.layout.sidebarOpen = parsed.layout.sidebarOpen;
        if (typeof parsed.layout.agentOpen === 'boolean') base.layout.agentOpen = parsed.layout.agentOpen;
        if (typeof parsed.layout.bottomOpen === 'boolean') base.layout.bottomOpen = parsed.layout.bottomOpen;
        if (typeof parsed.layout.sidebarWidth === 'number' && isFinite(parsed.layout.sidebarWidth)) base.layout.sidebarWidth = Math.max(180, Math.min(420, parsed.layout.sidebarWidth));
        if (typeof parsed.layout.agentWidth === 'number' && isFinite(parsed.layout.agentWidth)) base.layout.agentWidth = Math.max(280, Math.min(640, parsed.layout.agentWidth));
        if (typeof parsed.layout.bottomHeight === 'number' && isFinite(parsed.layout.bottomHeight)) base.layout.bottomHeight = Math.max(120, Math.min(480, parsed.layout.bottomHeight));
      }
      if (Array.isArray(parsed.openTabs)) base.openTabs = parsed.openTabs.filter(function (x) { return typeof x === 'string'; });
      if (typeof parsed.activeTabId === 'string' || parsed.activeTabId === null) base.activeTabId = parsed.activeTabId;
      if (Array.isArray(parsed.expandedFolders)) base.expandedFolders = parsed.expandedFolders.filter(function (x) { return typeof x === 'string'; });
      if (parsed.settings && typeof parsed.settings === 'object' && !Array.isArray(parsed.settings)) base.settings = Object.assign(base.settings, parsed.settings);
      if (Array.isArray(parsed.providers)) base.providers = sanitizeLoadedProviders(parsed.providers, base.providers);
      if (typeof parsed.selectedModelId === 'string' || parsed.selectedModelId === null) base.selectedModelId = parsed.selectedModelId;
      if (Array.isArray(parsed.tasks)) base.tasks = parsed.tasks.filter(function (t) { return t && typeof t === 'object' && typeof t.id === 'string'; });
      if (parsed.taskViewMode === 'kanban' || parsed.taskViewMode === 'list') base.taskViewMode = parsed.taskViewMode;
      if (typeof parsed.queuePaused === 'boolean') base.queuePaused = parsed.queuePaused;
      if (Array.isArray(parsed.skillsAndMcp)) base.skillsAndMcp = parsed.skillsAndMcp;
      return base;
    } catch (e) {
      return base;
    }
  }

  var state = loadState();

  function persist() {
    try {
      var safeProviders = state.providers.map(function (p) {
        return {
          id: p.id,
          name: p.name,
          status: p.status,
          enabled: p.enabled,
          endpoint: p.endpoint,
          credentialMask: p.credentialMask,
          hasCredential: !!p.hasCredential,
          quotaStatus: p.quotaStatus,
          quotaRemaining: p.quotaRemaining,
          resetTime: p.resetTime
        };
      });
      localStorage.setItem(STORAGE_KEY, JSON.stringify({
        activeView: state.activeView,
        activeProjectId: state.activeProjectId,
        layout: state.layout,
        openTabs: state.openTabs,
        activeTabId: state.activeTabId,
        expandedFolders: state.expandedFolders,
        settings: state.settings,
        providers: safeProviders,
        selectedModelId: state.selectedModelId,
        tasks: state.tasks,
        taskViewMode: state.taskViewMode,
        queuePaused: state.queuePaused,
        skillsAndMcp: state.skillsAndMcp
      }));
    } catch (e) {}
  }

  function applyThemeSettings() {
    document.documentElement.style.setProperty('--font-scale', String(state.settings.fontScale || 1));
    document.documentElement.setAttribute('data-reduced-motion', state.settings.reducedMotion ? 'true' : 'false');
  }

  function notify(reason) {
    applyThemeSettings();
    if (reason !== 'toast') persist();
    listeners.forEach(function (fn) { fn(state, reason || 'update'); });
  }

  function subscribe(fn) {
    listeners.push(fn);
    return function () {
      listeners = listeners.filter(function (l) { return l !== fn; });
    };
  }

  function getProvider(providerId) {
    return state.providers.find(function (p) { return p.id === providerId; });
  }

  function getModelEffectiveStatus(model) {
    var provider = getProvider(model.providerId);
    if (!provider || !provider.enabled) {
      return { availability: 'Disabled', eligible: false, reason: 'Provider disabled' };
    }
    if (provider.status === 'Error') {
      return { availability: 'Unavailable', eligible: false, reason: 'Provider error' };
    }
    if (model.quotaRemaining === 0 || model.baseAvailability === 'Exhausted') {
      return { availability: 'Exhausted', eligible: false, reason: 'Quota 0%' };
    }
    if (state.settings.zeroCostLock && !model.freeEligible) {
      return { availability: 'Blocked', eligible: false, reason: 'Zero Cost Lock ON' };
    }
    return { availability: model.baseAvailability, eligible: true, reason: '' };
  }

  function pickAutoModel(excludeIds) {
    var excluded = excludeIds || [];
    var mode = state.settings.routingMode;
    var candidates = state.models.filter(function (m) {
      if (excluded.indexOf(m.id) !== -1) return false;
      var eff = getModelEffectiveStatus(m);
      if (!eff.eligible) return false;
      if (m.quotaRemaining === 0) return false;
      return eff.availability === 'Ready' || eff.availability === 'Degraded';
    });
    if (!candidates.length) return null;
    candidates.sort(function (a, b) {
      if (mode === 'Fast') {
        var ta = a.ttftMs == null ? 9999 : a.ttftMs;
        var tb = b.ttftMs == null ? 9999 : b.ttftMs;
        return ta - tb;
      }
      if (mode === 'Max Coding') {
        var ca = a.codingScore == null ? -1 : a.codingScore;
        var cb = b.codingScore == null ? -1 : b.codingScore;
        return cb - ca;
      }
      if (mode === 'Eco') {
        var fa = a.freeEligible ? 1 : 0;
        var fb = b.freeEligible ? 1 : 0;
        if (fa !== fb) return fb - fa;
        return (b.quotaRemaining || 0) - (a.quotaRemaining || 0);
      }
      var scoreA = (a.codingScore || 50) + ((a.quotaRemaining || 30) * 0.2) - ((a.ttftMs || 500) * 0.02);
      var scoreB = (b.codingScore || 50) + ((b.quotaRemaining || 30) * 0.2) - ((b.ttftMs || 500) * 0.02);
      return scoreB - scoreA;
    });
    return candidates[0];
  }

  function ensureActiveModelValid() {
    var current = state.models.find(function (m) { return m.id === state.selectedModelId; });
    if (current && getModelEffectiveStatus(current).eligible) return;
    var fallback = pickAutoModel();
    state.selectedModelId = fallback ? fallback.id : null;
  }

  function hasDependencyCycle(taskId, candidateDeps) {
    var visited = {};
    var stack = (candidateDeps || []).slice();
    while (stack.length) {
      var cur = stack.pop();
      if (cur === taskId) return true;
      if (visited[cur]) continue;
      visited[cur] = true;
      var node = state.tasks.find(function (t) { return t.id === cur; });
      if (node && Array.isArray(node.dependencies)) {
        node.dependencies.forEach(function (d) { stack.push(d); });
      }
    }
    return false;
  }

  function areDependenciesDone(task) {
    if (!task.dependencies || !task.dependencies.length) return true;
    return task.dependencies.every(function (depId) {
      var dep = state.tasks.find(function (t) { return t.id === depId; });
      return dep && dep.state === 'Done';
    });
  }

  function syncTaskDependencies() {
    state.tasks.forEach(function (t) {
      if (t.state === 'Blocked' && areDependenciesDone(t)) {
        t.state = 'Queued';
      } else if ((t.state === 'Queued' || t.state === 'Running') && !areDependenciesDone(t)) {
        t.state = 'Blocked';
      }
    });
  }

  function advanceSequentialQueue() {
    syncTaskDependencies();
    if (state.queuePaused) return;
    if (state.settings.sequentialQueue) {
      var alreadyRunning = state.tasks.some(function (t) { return t.state === 'Running'; });
      if (alreadyRunning) return;
    }
    var next = state.tasks.find(function (t) { return t.state === 'Queued' && areDependenciesDone(t); });
    if (next) {
      next.state = 'Running';
      state.observatory.failoverHistory = state.observatory.failoverHistory;
    }
  }

  function showToast(msg, tone) {
    state.toast = { message: msg, tone: tone || 'info' };
    notify('toast');
  }

  function clearToast() {
    state.toast = null;
    notify('toast');
  }

  function setView(viewId) {
    state.activeView = viewId;
    notify('view');
  }

  function setLayout(patch) {
    state.layout = Object.assign({}, state.layout, patch);
    notify('layout');
  }

  function openFileTab(fileId) {
    if (state.openTabs.indexOf(fileId) === -1) {
      state.openTabs.push(fileId);
    }
    state.activeTabId = fileId;
    state.activeView = 'editor';
    notify('tabs');
  }

  function closeFileTab(fileId) {
    var idx = state.openTabs.indexOf(fileId);
    if (idx === -1) return;
    state.openTabs.splice(idx, 1);
    if (state.activeTabId === fileId) {
      state.activeTabId = state.openTabs[idx] || state.openTabs[idx - 1] || null;
    }
    notify('tabs');
  }

  function toggleFolder(folderId) {
    var idx = state.expandedFolders.indexOf(folderId);
    if (idx === -1) state.expandedFolders.push(folderId);
    else state.expandedFolders.splice(idx, 1);
    notify('sidebar');
  }

  function openProject(projectId) {
    var proj = state.projects.find(function (p) { return p.id === projectId; });
    if (!proj || proj.status === 'Missing') {
      showToast('Không thể mở dự án: thư mục cục bộ không tồn tại.', 'error');
      return;
    }
    state.activeProjectId = projectId;
    state.activeView = 'editor';
    notify('project');
  }

  function selectModel(modelId, manual) {
    var model = state.models.find(function (m) { return m.id === modelId; });
    if (!model) return;
    var eff = getModelEffectiveStatus(model);
    if (!eff.eligible) {
      showToast('Không thể chọn model: ' + eff.reason, 'warning');
      return;
    }
    state.selectedModelId = modelId;
    var sess = state.sessions.find(function (s) { return s.id === state.activeSessionId; });
    if (sess) sess.modelId = modelId;
    if (manual) {
      showToast('Đã chọn thủ công ' + model.name, 'info');
    } else {
      notify('model');
    }
  }

  function setRoutingMode(mode) {
    state.settings.routingMode = mode;
    var chosen = pickAutoModel();
    if (chosen) {
      state.selectedModelId = chosen.id;
      var sess = state.sessions.find(function (s) { return s.id === state.activeSessionId; });
      if (sess) sess.modelId = chosen.id;
    }
    notify('model');
  }

  function toggleProvider(providerId) {
    var p = getProvider(providerId);
    if (!p) return;
    p.enabled = !p.enabled;
    p.status = p.enabled ? 'Connected' : 'Disabled';
    ensureActiveModelValid();
    notify('provider');
  }

  function updateProvider(providerId, patch) {
    var p = getProvider(providerId);
    if (!p) return;
    Object.assign(p, patch);
    ensureActiveModelValid();
    notify('provider');
  }

  function addProvider(data) {
    var id = 'prov-' + Date.now();
    state.providers.push({
      id: id,
      name: data.name,
      status: 'Connected',
      enabled: true,
      endpoint: data.endpoint,
      credentialMask: data.credentialMask || '••••new1',
      hasCredential: true,
      quotaStatus: 'Unknown',
      quotaRemaining: null,
      resetTime: null
    });
    state.selectedProviderId = id;
    notify('provider');
  }

  function toggleZeroCostLock() {
    state.settings.zeroCostLock = !state.settings.zeroCostLock;
    ensureActiveModelValid();
    notify('settings');
  }

  function updateSetting(key, val) {
    state.settings[key] = val;
    if (key === 'zeroCostLock' || key === 'routingMode') {
      ensureActiveModelValid();
    }
    if (key === 'sequentialQueue') {
      advanceSequentialQueue();
    }
    notify('settings');
  }

  function restoreDefaultSettings() {
    state.settings = clone(window.Orbit.MockData.defaultSettings);
    ensureActiveModelValid();
    notify('settings');
    showToast('Đã khôi phục cài đặt mặc định.', 'success');
  }

  function createTask(payload) {
    var num = state.tasks.length + 101;
    var id = 'T-' + num;
    var deps = payload.dependencies || [];
    var task = {
      id: id,
      title: payload.title,
      state: payload.state || 'Queued',
      priority: payload.priority || 'P1',
      dependencies: deps,
      modelId: state.selectedModelId,
      sessionId: null,
      description: payload.description || ''
    };
    if (!areDependenciesDone(task) && (task.state === 'Queued' || task.state === 'Running')) {
      task.state = 'Blocked';
    }
    state.tasks.push(task);
    advanceSequentialQueue();
    state.selectedTaskId = id;
    notify('tasks');
  }

  function updateTask(taskId, patch) {
    var t = state.tasks.find(function (item) { return item.id === taskId; });
    if (!t) return false;
    if (Array.isArray(patch.dependencies) && hasDependencyCycle(taskId, patch.dependencies)) {
      showToast('Từ chối cập nhật: Phát hiện vòng lặp dependency (Cycle).', 'error');
      return false;
    }
    Object.assign(t, patch);
    syncTaskDependencies();
    advanceSequentialQueue();
    notify('tasks');
    return true;
  }

  function taskAction(taskId, action) {
    var t = state.tasks.find(function (item) { return item.id === taskId; });
    if (!t) return;
    if (action === 'pause') {
      if (t.state === 'Running') {
        t.state = 'Queued';
        state.queuePaused = true;
        state.toast = { message: 'Đã tạm dừng ' + t.id + ' và giữ hàng đợi ở trạng thái Paused.', tone: 'warning' };
      }
    } else if (action === 'resume') {
      if (!areDependenciesDone(t)) {
        t.state = 'Blocked';
        showToast('Task ' + t.id + ' đang bị chặn bởi dependency.', 'warning');
        return;
      }
      var hasRunning = state.tasks.some(function (x) { return x.state === 'Running' && x.id !== t.id; });
      if (state.settings.sequentialQueue && hasRunning) {
        t.state = 'Queued';
        showToast('Sequential Execution chỉ cho phép 1 task Running. Đã đưa ' + t.id + ' vào Queued.', 'info');
        return;
      }
      t.state = 'Running';
    } else if (action === 'retry') {
      if (t.state === 'Failed') {
        t.state = areDependenciesDone(t) ? 'Queued' : 'Blocked';
      }
    } else if (action === 'cancel') {
      t.state = 'Backlog';
    } else if (action === 'complete') {
      t.state = 'Done';
    } else if (action === 'review') {
      t.state = 'Review';
    }
    advanceSequentialQueue();
    notify('tasks');
  }

  function reorderQueuedTask(taskId, dir) {
    var queuedIndices = [];
    state.tasks.forEach(function (t, i) {
      if (t.state === 'Queued') queuedIndices.push(i);
    });
    var pos = queuedIndices.findIndex(function (idx) { return state.tasks[idx].id === taskId; });
    if (pos === -1) return;
    var targetPos = pos + dir;
    if (targetPos < 0 || targetPos >= queuedIndices.length) return;
    var i1 = queuedIndices[pos];
    var i2 = queuedIndices[targetPos];
    var tmp = state.tasks[i1];
    state.tasks[i1] = state.tasks[i2];
    state.tasks[i2] = tmp;
    notify('tasks');
  }

  function toggleQueuePaused() {
    state.queuePaused = !state.queuePaused;
    if (!state.queuePaused) advanceSequentialQueue();
    notify('tasks');
  }

  function addAgentSession(promptText, addToQueue) {
    var id = 'sess-' + (state.sessions.length + 1);
    var taskId = null;
    if (addToQueue) {
      createTask({ title: promptText.slice(0, 48), priority: 'P1', state: 'Queued', description: promptText });
      taskId = state.tasks[state.tasks.length - 1].id;
    }
    var sess = {
      id: id,
      title: promptText.slice(0, 22) || 'New Session',
      taskId: taskId,
      status: addToQueue ? 'Paused' : 'Planning',
      modelId: state.selectedModelId,
      checkpointId: 'ckpt-' + Date.now().toString().slice(-4),
      fileChanges: [],
      tokensIn: 240,
      tokensOut: 85,
      durationSec: 0.4,
      testResults: 'Chưa chạy',
      blocker: addToQueue ? 'Đang chờ trong Task Queue' : 'Không có',
      steps: [
        {
          id: 'st-' + Date.now(),
          state: 'Planning',
          title: 'Phân tích yêu cầu: ' + promptText.slice(0, 40),
          target: 'workspace',
          duration: '0.4s',
          tokens: 325,
          reasoning: 'Xây dựng kế hoạch thực thi local-first dựa trên trạng thái repo.',
          toolOutput: 'Queued / Planned with model ' + state.selectedModelId,
          reasoningOpen: false,
          outputOpen: false
        }
      ]
    };
    state.sessions.push(sess);
    state.activeSessionId = id;
    notify('agent');
  }

  function setSessionState(sessionId, status) {
    var sess = state.sessions.find(function (s) { return s.id === sessionId; });
    if (!sess) return;
    sess.status = status;
    if (status === 'Restoring checkpoint') {
      sess.steps.push({
        id: 'st-' + Date.now(),
        state: 'Restoring checkpoint',
        title: 'Khôi phục checkpoint ' + sess.checkpointId,
        target: sess.checkpointId,
        duration: '0.2s',
        tokens: 0,
        reasoning: 'Quay lại trạng thái an toàn trước khi sửa đổi.',
        toolOutput: 'Restored checkpoint ' + sess.checkpointId + ' cleanly.',
        reasoningOpen: false,
        outputOpen: false
      });
    }
    notify('agent');
  }

  function toggleStepCollapse(sessionId, stepId, field) {
    var sess = state.sessions.find(function (s) { return s.id === sessionId; });
    if (!sess) return;
    var step = sess.steps.find(function (st) { return st.id === stepId; });
    if (!step) return;
    step[field] = !step[field];
    notify('agent');
  }

  function clearFailoverTimers() {
    failoverTimers.forEach(function (t) { clearTimeout(t); });
    failoverTimers = [];
  }

  function runFailoverScenario() {
    clearFailoverTimers();
    var sess = state.sessions.find(function (s) { return s.id === 'sess-1'; }) || state.sessions[0];
    if (!sess) return;
    state.activeSessionId = sess.id;
    state.failoverRunning = true;
    state.failoverStatusText = 'Bước 1/7: Bắt đầu với model khả dụng';
    var startModel = state.models.find(function (m) { return m.id === state.selectedModelId && getModelEffectiveStatus(m).eligible; }) || pickAutoModel();
    if (!startModel) {
      state.failoverRunning = false;
      state.failoverStatusText = 'Thất bại: Không có model khả dụng';
      notify('failover');
      return;
    }
    state.selectedModelId = startModel.id;
    sess.modelId = startModel.id;
    sess.status = 'Running tools';
    sess.blocker = 'Không có';
    var runningTask = state.tasks.find(function (t) { return t.id === 'T-102'; });
    if (runningTask) runningTask.state = 'Running';
    notify('failover');

    var schedule = function (delay, fn) {
      var id = setTimeout(fn, delay);
      failoverTimers.push(id);
    };

    schedule(350, function () {
      state.failoverStatusText = 'Bước 2/7: Provider báo Rate Limited (429)';
      startModel.quotaRemaining = 0;
      startModel.baseAvailability = 'Exhausted';
      var p = getProvider(startModel.providerId);
      if (p) {
        p.quotaRemaining = 0;
        p.quotaStatus = '0% (Rate limited)';
      }
      sess.status = 'Rate limited';
      sess.steps.push({
        id: 'fo-2-' + Date.now(),
        state: 'Rate limited',
        title: startModel.name + ' trả HTTP 429 Rate Limited',
        target: startModel.providerId,
        duration: '0.1s',
        tokens: 0,
        reasoning: 'Quota tạm cạn trong phiên thực thi.',
        toolOutput: '429 Too Many Requests from ' + startModel.providerId,
        reasoningOpen: false,
        outputOpen: false
      });
      notify('failover');
    });

    schedule(700, function () {
      state.failoverStatusText = 'Bước 3/7: Agent tạo checkpoint bảo toàn ngữ cảnh';
      sess.checkpointId = 'ckpt-fo-' + Date.now().toString().slice(-3);
      sess.status = 'Restoring checkpoint';
      sess.steps.push({
        id: 'fo-3-' + Date.now(),
        state: 'Restoring checkpoint',
        title: 'Lưu & xác minh checkpoint ' + sess.checkpointId,
        target: sess.checkpointId,
        duration: '0.2s',
        tokens: 0,
        reasoning: 'Đảm bảo không mất diff và ngữ cảnh khi chuyển provider.',
        toolOutput: 'Checkpoint ' + sess.checkpointId + ' committed locally.',
        reasoningOpen: false,
        outputOpen: false
      });
      notify('failover');
    });

    schedule(1050, function () {
      state.failoverStatusText = 'Bước 4/7: Router chọn provider & model tương thích';
      var nextModel = pickAutoModel([startModel.id]);
      if (!nextModel) {
        sess.status = 'Failed';
        sess.blocker = 'Không còn model tương thích khả dụng';
        state.failoverStatusText = 'Thất bại: Không còn model thay thế khả dụng';
        state.failoverRunning = false;
        showToast('Failover thất bại: Không còn model thay thế khả dụng.', 'error');
        notify('failover');
        return;
      }
      sess.status = 'Switching provider';
      state.selectedModelId = nextModel.id;
      sess.modelId = nextModel.id;
      state.observatory.failoverHistory.unshift({
        time: new Date().toTimeString().slice(0, 8),
        from: startModel.name,
        to: nextModel.name,
        reason: '429 Rate Limited',
        checkpoint: sess.checkpointId,
        outcome: 'Recovered'
      });
      sess.steps.push({
        id: 'fo-4-' + Date.now(),
        state: 'Switching provider',
        title: 'Chuyển sang ' + nextModel.name + ' (' + nextModel.providerId + ')',
        target: nextModel.id,
        duration: '0.2s',
        tokens: 0,
        reasoning: 'Thỏa mãn Zero Cost Lock và quota còn lại ' + (nextModel.quotaRemaining != null ? nextModel.quotaRemaining + '%' : 'Unknown'),
        toolOutput: 'Switched route -> ' + nextModel.name,
        reasoningOpen: false,
        outputOpen: false
      });
      notify('failover');
    });

    schedule(1400, function () {
      state.failoverStatusText = 'Bước 5/7: Tiếp tục thực thi & chạy kiểm thử';
      sess.status = 'Testing';
      sess.tokensIn += 640;
      sess.tokensOut += 290;
      sess.durationSec = Number((sess.durationSec + 1.1).toFixed(1));
      state.observatory.tokensIn += 640;
      state.observatory.tokensOut += 290;
      state.observatory.tokPerSec = 91;
      state.observatory.sparkline = state.observatory.sparkline.slice(1).concat([91]);
      sess.steps.push({
        id: 'fo-5-' + Date.now(),
        state: 'Testing',
        title: 'Chạy automated check sau failover',
        target: '12 assertions',
        duration: '1.1s',
        tokens: 930,
        reasoning: 'Xác minh không có regression sau khi khôi phục checkpoint.',
        toolOutput: '12 passed, 0 failed.',
        reasoningOpen: false,
        outputOpen: false
      });
      notify('failover');
    });

    schedule(1750, function () {
      state.failoverStatusText = 'Bước 6-7/7: Hoàn tất task & Queue nạp task tiếp theo';
      sess.status = 'Completed';
      sess.testResults = '12 Passed / 0 Failed';
      sess.steps.push({
        id: 'fo-6-' + Date.now(),
        state: 'Completed',
        title: 'Hoàn thành task qua automatic failover',
        target: sess.checkpointId,
        duration: '0.1s',
        tokens: 0,
        reasoning: 'Hoàn tất an toàn, kích hoạt Sequential Queue bước kế.',
        toolOutput: 'Task marked Done; next unblocked task queued to Running.',
        reasoningOpen: false,
        outputOpen: false
      });
      if (runningTask) runningTask.state = 'Done';
      advanceSequentialQueue();
      state.failoverRunning = false;
      showToast('Failover hoàn tất: T-102 Done và Queue đã kích hoạt task kế tiếp.', 'success');
      notify('failover');
    });
  }

  function resetPrototypeData() {
    clearFailoverTimers();
    localStorage.removeItem(STORAGE_KEY);
    state = buildInitialState();
    notify('reset');
    showToast('Đã đặt lại toàn bộ dữ liệu prototype.', 'info');
  }

  applyThemeSettings();

  return {
    getState: function () { return state; },
    subscribe: subscribe,
    getProvider: getProvider,
    getModelEffectiveStatus: getModelEffectiveStatus,
    pickAutoModel: pickAutoModel,
    areDependenciesDone: areDependenciesDone,
    setView: setView,
    setLayout: setLayout,
    openFileTab: openFileTab,
    closeFileTab: closeFileTab,
    toggleFolder: toggleFolder,
    openProject: openProject,
    selectModel: selectModel,
    setRoutingMode: setRoutingMode,
    toggleProvider: toggleProvider,
    updateProvider: updateProvider,
    addProvider: addProvider,
    toggleZeroCostLock: toggleZeroCostLock,
    updateSetting: updateSetting,
    restoreDefaultSettings: restoreDefaultSettings,
    createTask: createTask,
    updateTask: updateTask,
    taskAction: taskAction,
    reorderQueuedTask: reorderQueuedTask,
    toggleQueuePaused: toggleQueuePaused,
    addAgentSession: addAgentSession,
    setSessionState: setSessionState,
    toggleStepCollapse: toggleStepCollapse,
    runFailoverScenario: runFailoverScenario,
    resetPrototypeData: resetPrototypeData,
    showToast: showToast,
    clearToast: clearToast,
    notify: notify
  };
})();
