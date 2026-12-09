window.Orbit = window.Orbit || {};

window.Orbit.ViewsAI = (function () {
  var Icons = window.Orbit.Icons;
  var C = window.Orbit.Components;
  var Store = window.Orbit.Store;

  function renderModelIntelligence(state) {
    var f = state.modelFilter;
    var modes = ['Auto', 'Fast', 'Max Coding', 'Eco'];
    var filtered = state.models.filter(function (m) {
      if (f.provider !== 'all' && m.providerId !== f.provider) return false;
      if (f.freeOnly && !m.freeEligible) return false;
      if (f.query) {
        var q = f.query.toLowerCase();
        var prov = Store.getProvider(m.providerId);
        var hay = (m.name + ' ' + (prov ? prov.name : m.providerId) + ' ' + m.benchmarkSource).toLowerCase();
        if (hay.indexOf(q) === -1) return false;
      }
      return true;
    }).slice();

    filtered.sort(function (a, b) {
      var av, bv;
      if (f.sortBy === 'codingScore') {
        av = a.codingScore == null ? -1 : a.codingScore;
        bv = b.codingScore == null ? -1 : b.codingScore;
      } else if (f.sortBy === 'speed') {
        av = a.tokPerSec == null ? -1 : a.tokPerSec;
        bv = b.tokPerSec == null ? -1 : b.tokPerSec;
      } else if (f.sortBy === 'quota') {
        av = a.quotaRemaining == null ? -1 : a.quotaRemaining;
        bv = b.quotaRemaining == null ? -1 : b.quotaRemaining;
      } else {
        var order = { confirmed: 3, estimated: 2, stale: 1, unknown: 0 };
        av = order[a.trust] || 0;
        bv = order[b.trust] || 0;
      }
      return f.sortDir === 'asc' ? av - bv : bv - av;
    });

    var activeModel = state.models.find(function (m) { return m.id === state.selectedModelId; });
    var providerOptions = '<option value="all">Tất cả Provider</option>' + state.providers.map(function (p) {
      return '<option value="' + C.esc(p.id) + '"' + (f.provider === p.id ? ' selected' : '') + '>' + C.esc(p.name) + '</option>';
    }).join('');

    var rowsHtml = filtered.length
      ? filtered.map(function (m) {
          var prov = Store.getProvider(m.providerId);
          var eff = Store.getModelEffectiveStatus(m);
          var isSel = state.selectedModelId === m.id;
          var trustLabel = m.trust === 'confirmed' ? 'Confirmed' : (m.trust === 'estimated' ? 'Estimated' : (m.trust === 'stale' ? 'Stale' : 'Unknown'));
          return (
            '<tr class="' + (isSel ? 'is-selected' : '') + (!eff.eligible ? ' is-disabled' : '') + '" data-model-id="' + C.esc(m.id) + '" tabindex="0" data-action="select-model-row">' +
              '<td>' +
                '<div class="model-name-cell">' +
                  '<button type="button" class="btn btn-compact ' + (isSel ? 'btn-primary' : '') + '" data-action="select-model" data-id="' + C.esc(m.id) + '"' + (!eff.eligible ? ' disabled' : '') + '>' +
                    (isSel ? 'Active' : 'Select') +
                  '</button>' +
                  '<strong class="truncate" title="' + C.esc(m.name) + '">' + C.esc(m.name) + '</strong>' +
                '</div>' +
              '</td>' +
              '<td>' + C.esc(prov ? prov.name : m.providerId) + '</td>' +
              '<td class="tabular">' + (m.codingScore != null ? m.codingScore.toFixed(1) : '—') + '</td>' +
              '<td><div>' + C.esc(m.benchmarkSource) + '</div><div class="text-muted" style="font-size:var(--text-metadata)">' + C.esc(m.updatedAt || 'Unknown') + '</div></td>' +
              '<td>' + C.badge(trustLabel, C.toneForState(m.trust)) + '</td>' +
              '<td class="tabular">' + (m.tokPerSec != null ? m.tokPerSec + ' t/s' : '—') + '</td>' +
              '<td class="tabular">' + (m.ttftMs != null ? m.ttftMs + 'ms' : '—') + '</td>' +
              '<td class="tabular">' + (m.quotaRemaining != null ? m.quotaRemaining + '%' : 'Unknown') + '</td>' +
              '<td class="tabular">' + C.esc(m.resetTime || '—') + '</td>' +
              '<td class="tabular">' + C.esc(m.contextWindow) + '</td>' +
              '<td>' + (m.toolCalling ? C.badge('Yes', 'success') : C.badge('No', 'neutral')) + '</td>' +
              '<td>' + C.badge(eff.availability, C.toneForState(eff.availability)) + (eff.reason ? '<div class="text-muted" style="font-size:var(--text-metadata)">' + C.esc(eff.reason) + '</div>' : '') + '</td>' +
              '<td>' + (m.freeEligible ? C.badge('Free', 'success') : C.badge('Paid', 'warning')) + '</td>' +
            '</tr>'
          );
        }).join('')
      : '<tr><td colspan="13"><div class="empty-state"><div>Không tìm thấy model phù hợp bộ lọc</div><button type="button" class="btn btn-compact" data-action="reset-model-filter">Đặt lại bộ lọc</button></td></tr>';

    return (
      '<div class="view-scroll">' +
        '<div class="view-header">' +
          '<div>' +
            '<h1 class="view-title">Model Intelligence</h1>' +
            '<p class="view-subtitle">Xếp hạng coding benchmark, tốc độ, hạn mức thực tế và tự động định tuyến</p>' +
          '</div>' +
          '<div class="toolbar">' +
            '<div class="segmented" role="group" aria-label="Chế độ chọn model">' +
              modes.map(function (md) {
                return '<button type="button" class="segmented-btn' + (state.settings.routingMode === md ? ' is-active' : '') + '" data-action="set-routing-mode" data-id="' + C.esc(md) + '">' + C.esc(md) + '</button>';
              }).join('') +
            '</div>' +
            '<button type="button" class="btn" data-action="auto-select-model">' + Icons.get('play') + '<span>Auto Select</span></button>' +
            '<button type="button" class="btn" data-action="refresh-ranking">' + Icons.get('refresh') + '<span>Refresh Ranking</span></button>' +
          '</div>' +
        '</div>' +
        '<div class="toolbar" style="justify-content:space-between">' +
          '<div class="toolbar">' +
            '<input type="search" class="input" id="model-search-input" data-focus-id="model-search-input" placeholder="Tìm tên model, provider, benchmark..." value="' + C.esc(f.query) + '" data-action="model-search" aria-label="Tìm kiếm model">' +
            '<select class="select" data-action="model-filter-provider" aria-label="Lọc theo provider">' + providerOptions + '</select>' +
            '<label style="display:inline-flex;align-items:center;gap:6px;cursor:pointer">' +
              '<input type="checkbox" data-action="model-free-only"' + (f.freeOnly ? ' checked' : '') + '>' +
              '<span>Chỉ Free</span>' +
            '</label>' +
          '</div>' +
          '<div class="toolbar">' +
            '<span class="text-secondary" style="font-size:var(--text-metadata)">Sắp xếp:</span>' +
            '<select class="select" data-action="model-sort" aria-label="Sắp xếp model">' +
              '<option value="codingScore"' + (f.sortBy === 'codingScore' ? ' selected' : '') + '>Coding Score</option>' +
              '<option value="speed"' + (f.sortBy === 'speed' ? ' selected' : '') + '>Speed (tok/s)</option>' +
              '<option value="quota"' + (f.sortBy === 'quota' ? ' selected' : '') + '>Quota Remaining</option>' +
              '<option value="reliability"' + (f.sortBy === 'reliability' ? ' selected' : '') + '>Reliability</option>' +
            '</select>' +
            '<button type="button" class="btn btn-compact" data-action="toggle-zero-cost">' +
              Icons.get('lock') +
              '<span>Zero Cost Lock: ' + (state.settings.zeroCostLock ? 'ON' : 'OFF') + '</span>' +
            '</button>' +
          '</div>' +
        '</div>' +
        '<div class="table-wrap">' +
          '<table class="data-table">' +
            '<thead><tr>' +
              '<th>Model</th><th>Provider</th><th>Score</th><th>Source / Updated</th><th>Trust</th><th>Speed</th><th>TTFT</th><th>Quota</th><th>Reset</th><th>Ctx</th><th>Tools</th><th>Availability</th><th>Eligibility</th>' +
            '</tr></thead>' +
            '<tbody>' + rowsHtml + '</tbody>' +
          '</table>' +
        '</div>' +
        '<div class="card" style="display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:8px">' +
          '<span class="truncate" style="max-width:460px" title="' + C.esc(activeModel ? activeModel.name : 'Không có') + '"><strong>Đang chọn:</strong> ' + C.esc(activeModel ? activeModel.name : 'Không có') + ' (' + C.esc(state.settings.routingMode) + ')</span>' +
          '<span class="text-muted" style="font-size:var(--text-metadata)">Model hết quota (0%) bị loại khỏi Auto-select; dữ liệu chưa có hiển thị — / Unknown.</span>' +
        '</div>' +
      '</div>'
    );
  }

  function renderSparklineSvg(values) {
    if (!values || !values.length) return '';
    var max = Math.max.apply(null, values.concat([100]));
    var min = 0;
    var w = 320;
    var h = 76;
    var pts = values.map(function (v, idx) {
      var x = Math.round((idx / Math.max(1, values.length - 1)) * (w - 16)) + 8;
      var y = Math.round(h - 10 - ((v - min) / (max - min)) * (h - 20));
      return x + ',' + y;
    }).join(' ');
    return (
      '<svg class="svg-chart" viewBox="0 0 ' + w + ' ' + h + '" role="img" aria-label="Biểu đồ tốc độ token mỗi giây">' +
        '<line x1="8" y1="18" x2="' + (w - 8) + '" y2="18" stroke="var(--border-default)" stroke-width="1"/>' +
        '<line x1="8" y1="42" x2="' + (w - 8) + '" y2="42" stroke="var(--border-default)" stroke-width="1"/>' +
        '<line x1="8" y1="66" x2="' + (w - 8) + '" y2="66" stroke="var(--border-default)" stroke-width="1"/>' +
        '<polyline fill="none" stroke="var(--text-primary)" stroke-width="1.5" points="' + pts + '"/>' +
      '</svg>'
    );
  }

  function renderObservatory(state) {
    var obs = state.observatory;
    var quotaRows = state.providers.map(function (p) {
      var pct = p.quotaRemaining;
      var fillClass = pct == null ? '' : (pct <= 10 ? 'is-error' : (pct <= 30 ? 'is-warning' : 'is-success'));
      return (
        '<tr>' +
          '<td><strong>' + C.esc(p.name) + '</strong></td>' +
          '<td>' + C.badge(p.enabled ? p.status : 'Disabled', C.toneForState(p.enabled ? p.status : 'Disabled')) + '</td>' +
          '<td style="min-width:160px">' +
            (pct != null
              ? '<div style="display:flex;align-items:center;gap:8px"><div class="progress-track"><div class="progress-fill ' + fillClass + '" style="width:' + pct + '%"></div></div><span class="tabular">' + pct + '%</span></div>'
              : '<span class="text-muted">Unknown (—)</span>') +
          '</td>' +
          '<td class="tabular">' + C.esc(p.resetTime || '—') + '</td>' +
        '</tr>'
      );
    }).join('');

    var failoverRows = obs.failoverHistory.length
      ? obs.failoverHistory.map(function (h) {
          return (
            '<tr>' +
              '<td class="tabular">' + C.esc(h.time) + '</td>' +
              '<td class="mono">' + C.esc(h.from) + ' → ' + C.esc(h.to) + '</td>' +
              '<td>' + C.esc(h.reason) + '</td>' +
              '<td class="mono">' + C.esc(h.checkpoint) + '</td>' +
              '<td>' + C.badge(h.outcome, C.toneForState(h.outcome)) + '</td>' +
            '</tr>'
          );
        }).join('')
      : '<tr><td colspan="5" class="text-muted">Chưa có sự kiện failover nào.</td></tr>';

    return (
      '<div class="view-scroll">' +
        '<div class="view-header">' +
          '<div>' +
            '<h1 class="view-title">AI Observatory</h1>' +
            '<p class="view-subtitle">Giám sát thông lượng token, độ trễ, hạn mức provider và lịch sử failover</p>' +
          '</div>' +
          '<div class="toolbar">' +
            C.badge('Zero Cost Lock: ' + (state.settings.zeroCostLock ? 'ON' : 'OFF'), state.settings.zeroCostLock ? 'success' : 'warning', 'lock') +
            '<button type="button" class="btn btn-primary" data-action="run-failover"' + (state.failoverRunning ? ' disabled' : '') + '>' + Icons.get('play') + '<span>Kích hoạt Failover Scenario</span></button>' +
          '</div>' +
        '</div>' +
        '<div class="card-grid">' +
          '<div class="metric-card"><div class="metric-label"><span>Live Token/s</span>' + C.badge('Active', 'info') + '</div><div class="metric-value tabular">' + obs.tokPerSec + ' t/s</div><div class="metric-meta">Phiên hiện tại (không polling nền)</div></div>' +
          '<div class="metric-card"><div class="metric-label"><span>TTFT</span></div><div class="metric-value tabular">' + obs.ttftMs + ' ms</div><div class="metric-meta">Time to first token</div></div>' +
          '<div class="metric-card"><div class="metric-label"><span>Input / Output Tokens</span></div><div class="metric-value tabular">' + obs.tokensIn + ' / ' + obs.tokensOut + '</div><div class="metric-meta">Tổng phiên local</div></div>' +
          '<div class="metric-card"><div class="metric-label"><span>Context Utilization</span></div><div class="metric-value tabular">' + obs.contextUsedPct + '%</div><div class="progress-track"><div class="progress-fill is-info" style="width:' + obs.contextUsedPct + '%"></div></div></div>' +
          '<div class="metric-card"><div class="metric-label"><span>Cache Hit Rate</span></div><div class="metric-value tabular">' + obs.cacheHitPct + '%</div><div class="metric-meta">Prompt prefix reuse</div></div>' +
          '<div class="metric-card"><div class="metric-label"><span>Request Success Rate</span></div><div class="metric-value tabular">' + obs.successRatePct + '%</div><div class="metric-meta">Sau automatic failover</div></div>' +
          '<div class="metric-card"><div class="metric-label"><span>Task Efficiency</span></div><div class="metric-value tabular">' + C.esc(obs.taskEfficiency) + '</div><div class="metric-meta">Trung bình mỗi task</div></div>' +
        '</div>' +
        '<div class="card">' +
          '<div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:8px">' +
            '<span class="panel-heading">Throughput Trend (tok/s)</span>' +
            '<span class="text-muted tabular" style="font-size:var(--text-metadata)">' + obs.sparkline.join(' · ') + '</span>' +
          '</div>' +
          renderSparklineSvg(obs.sparkline) +
        '</div>' +
        '<div class="table-wrap">' +
          '<div class="panel-header"><span class="panel-heading">Provider Quota & Reset Time</span></div>' +
          '<table class="data-table"><thead><tr><th>Provider</th><th>Trạng thái</th><th>Quota Remaining</th><th>Reset Time</th></tr></thead><tbody>' + quotaRows + '</tbody></table>' +
        '</div>' +
        '<div class="table-wrap">' +
          '<div class="panel-header"><span class="panel-heading">Failover History</span><span class="text-muted" style="font-size:var(--text-metadata)">' + C.esc(state.failoverStatusText) + '</span></div>' +
          '<table class="data-table"><thead><tr><th>Thời gian</th><th>Chuyển tuyến</th><th>Lý do</th><th>Checkpoint</th><th>Kết quả</th></tr></thead><tbody>' + failoverRows + '</tbody></table>' +
        '</div>' +
      '</div>'
    );
  }

  return {
    renderModelIntelligence: renderModelIntelligence,
    renderObservatory: renderObservatory
  };
})();
