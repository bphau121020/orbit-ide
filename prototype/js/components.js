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

  function editorHighlight(source, lang, options) {
    var text = String(source || '').slice(0, 240000);
    var language = String(lang || 'plaintext').toLowerCase();
    var keywords = {
      rust: 'use pub fn let mut if else return match struct enum impl trait true false Some None mod crate self',
      typescript: 'const let var function return export import type interface class new if else true false async await',
      javascript: 'const let var function return export import class new if else true false async await',
      python: 'def return import from as class if else elif for in True False None and or not',
      html: 'main button div span h1 data-state',
      css: 'root color background display flex',
      json: 'true false null',
      markdown: ''
    };
    var kw = Object.create(null);
    (keywords[language] || '').split(/\s+/).forEach(function (word) { if (word) kw[word] = true; });
    var out = '';
    var i = 0;
    var lineComment = language === 'python' || language === 'shell' ? '#' : '//';
    var isHtml = language === 'html' || language === 'xml';
    var isCss = language === 'css' || language === 'scss';
    var isMarkdown = language === 'markdown';
    var bracketStack = [];
    var pairs = { ')': '(', ']': '[', '}': '{' };
    var bracketClass = { '(': 'round', ')': 'round', '[': 'square', ']': 'square', '{': 'curly', '}': 'curly' };
    function token(cls, value) { return '<span class="editor-token ' + cls + '">' + esc(value) + '</span>'; }
    function colorToken(value) {
      var valid = /^(#[0-9a-fA-F]{3,8}|rgba?\([^)]{1,40}\)|hsla?\([^)]{1,40}\))$/.test(value);
      return valid ? '<span class="editor-color-token"><span class="editor-color-swatch" style="background:' + esc(value) + '"></span>' + esc(value) + '</span>' : esc(value);
    }
    while (i < text.length) {
      if (text[i] === '\n') { out += '\n'; i += 1; continue; }
      if (text.slice(i, i + 4) === '<!--') {
        var htmlEnd = text.indexOf('-->', i + 4); if (htmlEnd < 0) htmlEnd = text.length;
        var htmlComment = text.slice(i, Math.min(text.length, htmlEnd + 3)); out += token('tok-comment', htmlComment); i += htmlComment.length; continue;
      }
      if (isHtml && text[i] === '<') {
        var tagEnd = text.indexOf('>', i + 1); if (tagEnd < 0) tagEnd = text.length - 1;
        var tag = text.slice(i, tagEnd + 1);
        out += token('tok-tag', tag); i += tag.length; continue;
      }
      if (text.slice(i, i + lineComment.length) === lineComment) {
        var end = text.indexOf('\n', i); if (end < 0) end = text.length;
        out += token('tok-comment', text.slice(i, end)); i = end; continue;
      }
      if (isCss && text[i] === '/' && text[i + 1] === '*') {
        var cssEnd = text.indexOf('*/', i + 2); if (cssEnd < 0) cssEnd = text.length - 2;
        var cssComment = text.slice(i, cssEnd + 2); out += token('tok-comment', cssComment); i += cssComment.length; continue;
      }
      if (text[i] === '"' || text[i] === "'" || text[i] === '`') {
        var quote = text[i]; var start = i; i += 1;
        while (i < text.length) { if (text[i] === '\\') { i += 2; continue; } if (text[i] === quote) { i += 1; break; } i += 1; }
        out += token('tok-string', text.slice(start, i)); continue;
      }
      var colorMatch = text.slice(i).match(/^(#[0-9a-fA-F]{3,8}|rgba?\([^)]{1,40}\)|hsla?\([^)]{1,40}\))/);
      if (colorMatch) { out += options && options.colors === false ? esc(colorMatch[1]) : colorToken(colorMatch[1]); i += colorMatch[1].length; continue; }
      if (/\d/.test(text[i]) && (i === 0 || !/[A-Za-z_$]/.test(text[i - 1]))) {
        var numberMatch = text.slice(i).match(/^\d+(?:\.\d+)?/)[0]; out += token('tok-number', numberMatch); i += numberMatch.length; continue;
      }
      if (/[A-Za-z_$]/.test(text[i])) {
        var wordMatch = text.slice(i).match(/^[A-Za-z_$][\w$-]*/)[0];
        var next = text[i + wordMatch.length];
        var cls = kw[wordMatch] ? 'tok-keyword' : (next === '(' ? 'tok-function' : (isHtml && wordMatch.indexOf('data-') === 0 ? 'tok-attribute' : 'tok-identifier'));
        out += token(cls, wordMatch); i += wordMatch.length; continue;
      }
      if (bracketClass[text[i]]) {
        var bracket = text[i]; var unmatched = false;
        if (pairs[bracket]) { if (bracketStack.length && bracketStack[bracketStack.length - 1].char === pairs[bracket]) bracketStack.pop(); else unmatched = true; }
        else bracketStack.push({ char: bracket });
        out += options && options.brackets === false ? esc(bracket) : token('tok-bracket bracket-' + bracketClass[bracket] + (unmatched ? ' bracket-unmatched' : ''), bracket); i += 1; continue;
      }
      out += esc(text[i]); i += 1;
    }
    if (isMarkdown) out = out.replace(/(^|\n)(#+[^\n]*)/g, '$1<span class="editor-token tok-heading">$2</span>');
    return out;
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
    editorHighlight: editorHighlight,
    openModal: openModal
  };
})();
