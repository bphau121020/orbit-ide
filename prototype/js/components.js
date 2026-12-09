window.Orbit = window.Orbit || {};

window.Orbit.Components = (function () {
  var Icons = window.Orbit.Icons;

  function esc(str) {
    if (str === null || str === undefined) return '';
    return String(str)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function badge(label, tone, iconName) {
    var cls = 'badge badge-' + (tone || 'neutral');
    var prefix = iconName ? Icons.get(iconName) : '<span class="badge-dot" aria-hidden="true"></span>';
    return '<span class="' + cls + '">' + prefix + '<span>' + esc(label) + '</span></span>';
  }

  function switchControl(id, checked, label, tone, disabled) {
    return '<button type="button" class="switch" role="switch" id="' + esc(id) + '" aria-checked="' + (checked ? 'true' : 'false') + '" aria-label="' + esc(label) + '" data-tone="' + esc(tone || 'default') + '"' + (disabled ? ' disabled' : '') + '><span class="switch-thumb"></span></button>';
  }

  function toneForState(stateName) {
    var s = String(stateName || '').toLowerCase();
    if (['done', 'completed', 'connected', 'ready', 'confirmed', 'installed', 'passed', 'recovered', 'active'].indexOf(s) !== -1) return 'success';
    if (['warning', 'waiting approval', 'rate limited', 'switching provider', 'stale', 'degraded', 'blocked', 'paused', 'lazy (on-demand)'].indexOf(s) !== -1) return 'warning';
    if (['failed', 'error', 'exhausted', 'missing', 'disconnected', 'unavailable'].indexOf(s) !== -1) return 'error';
    if (['running', 'planning', 'reading files', 'editing files', 'running tools', 'testing', 'restoring checkpoint', 'estimated', 'queued'].indexOf(s) !== -1) return 'info';
    return 'neutral';
  }

  function highlightLine(line, lang) {
    var safe = esc(line);
    if (lang === 'rust') {
      safe = safe.replace(/\b(use|pub|fn|let|mut|if|return|match|struct|enum|Some|None)\b/g, '<span class="tok-kw">$1</span>');
      safe = safe.replace(/(&quot;.*?&quot;)/g, '<span class="tok-str">$1</span>');
    } else if (lang === 'json') {
      safe = safe.replace(/(&quot;[^&]+?&quot;)(\s*:)/g, '<span class="tok-kw">$1</span>$2');
      safe = safe.replace(/:\s*(&quot;[^&]*?&quot;)/g, ': <span class="tok-str">$1</span>');
    } else if (lang === 'markdown') {
      safe = safe.replace(/^(#+\s.*)$/, '<span class="tok-kw">$1</span>');
    }
    return safe;
  }

  function openModal(options) {
    var root = document.getElementById('modal-root');
    var prevFocus = document.activeElement;
    root.innerHTML =
      '<div class="modal-backdrop" data-modal-close="1">' +
        '<div class="modal-dialog" role="dialog" aria-modal="true" aria-labelledby="modal-title">' +
          '<div class="modal-header">' +
            '<strong id="modal-title">' + esc(options.title) + '</strong>' +
            '<button type="button" class="icon-btn" data-modal-close="1" aria-label="Đóng hộp thoại">' + Icons.get('close') + '</button>' +
          '</div>' +
          '<div class="modal-body">' + options.body + '</div>' +
          (options.footer ? '<div class="modal-footer">' + options.footer + '</div>' : '') +
        '</div>' +
      '</div>';

    var dialog = root.querySelector('.modal-dialog');
    var focusable = dialog.querySelectorAll('button, input, select, textarea, [tabindex]:not([tabindex="-1"])');
    if (focusable.length) focusable[0].focus();

    function close() {
      root.innerHTML = '';
      document.removeEventListener('keydown', onKey);
      root.removeEventListener('click', onBackdrop);
      if (prevFocus && document.contains(prevFocus) && typeof prevFocus.focus === 'function') prevFocus.focus();
    }

    function onKey(e) {
      if (e.key === 'Escape') {
        e.preventDefault();
        close();
      } else if (e.key === 'Tab' && focusable.length) {
        var first = focusable[0];
        var last = focusable[focusable.length - 1];
        if (e.shiftKey && document.activeElement === first) {
          e.preventDefault();
          last.focus();
        } else if (!e.shiftKey && document.activeElement === last) {
          e.preventDefault();
          first.focus();
        }
      }
    }

    function onBackdrop(e) {
      var closeTrigger = e.target && e.target.closest ? e.target.closest('[data-modal-close="1"]') : null;
      if ((e.target.getAttribute && e.target.getAttribute('data-modal-close') === '1') || (closeTrigger && closeTrigger.tagName === 'BUTTON')) {
        close();
      }
    }

    document.addEventListener('keydown', onKey);
    root.addEventListener('click', onBackdrop);

    if (options.onMount) options.onMount(dialog, close);
  }

  return {
    esc: esc,
    badge: badge,
    switchControl: switchControl,
    toneForState: toneForState,
    highlightLine: highlightLine,
    openModal: openModal
  };
})();
