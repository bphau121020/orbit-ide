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
    var input = state.explorerInput;
    var inputHtml = input
      ? '<div class="explorer-inline-editor"><input class="input explorer-inline-input" data-action="explorer-input" value="' + C.esc(input.value || '') + '" aria-label="Synthetic entry name"><button type="button" class="icon-btn" data-action="explorer-commit" aria-label="Confirm">✓</button><button type="button" class="icon-btn" data-action="explorer-cancel" aria-label="Cancel">×</button>' + (input.error ? '<div class="explorer-input-error">' + C.esc(input.error) + '</div>' : '') + '</div>'
      : '';
    var toolbar = '<div class="explorer-toolbar" aria-label="Explorer actions"><span class="panel-heading">Explorer <span class="synthetic-label">Synthetic FS</span></span><span class="explorer-actions"><button type="button" class="icon-btn" data-action="new-file" aria-label="New File" title="New File">＋</button><button type="button" class="icon-btn" data-action="new-folder" aria-label="New Folder" title="New Folder">＋▱</button><button type="button" class="icon-btn" data-action="refresh-files" aria-label="Refresh Explorer" title="Refresh">↻</button><button type="button" class="icon-btn" data-action="collapse-folders" aria-label="Collapse All" title="Collapse All">⌄</button></span></div>';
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
    html = toolbar + inputHtml + html;
    return html;
  }

  function renderExplorerContextMenu(state) {
    var menu = state.explorerMenu;
    if (!menu) return '';
    var item = state.files.find(function (file) { return file.id === menu.id; });
    if (!item) return '';
    return '<div class="explorer-context-menu" style="left:' + menu.x + 'px;top:' + menu.y + 'px" role="menu" data-context-id="' + C.esc(item.id) + '">' +
      '<div class="context-menu-title">' + C.esc(item.name) + '</div>' +
      '<button type="button" data-action="context-open" data-id="' + C.esc(item.id) + '" role="menuitem">Open</button>' +
      '<button type="button" data-action="context-rename" data-id="' + C.esc(item.id) + '" role="menuitem">Rename</button>' +
      '<button type="button" data-action="context-delete" data-id="' + C.esc(item.id) + '" role="menuitem">Delete</button>' +
      '<button type="button" data-action="context-copy-path" data-id="' + C.esc(item.id) + '" role="menuitem">Copy Path</button>' +
      (item.type === 'file' ? '<button type="button" data-action="context-add-agent" data-id="' + C.esc(item.id) + '" role="menuitem">Add to Agent Context</button>' : '') +
      '</div>';
  }


  function buildEditorFoldRanges(content, language) {
    var lines = String(content || '').split('\n');
    var lang = String(language || '').toLowerCase();
    var ranges = [];
    var braceStack = [];
    var htmlStack = [];
    var blockComment = false;
    var htmlComment = false;
    var voidTags = { area: true, base: true, br: true, col: true, embed: true, hr: true, img: true, input: true, link: true, meta: true, param: true, source: true, track: true, wbr: true };

    function cleanLine(raw) {
      var out = '';
      var quote = '';
      var i = 0;
      while (i < raw.length) {
        if (htmlComment) {
          if (raw.slice(i, i + 3) === '-->') { htmlComment = false; out += '   '; i += 3; } else { out += ' '; i += 1; }
          continue;
        }
        if (blockComment) {
          if (raw.slice(i, i + 2) === '*/') { blockComment = false; out += '  '; i += 2; } else { out += ' '; i += 1; }
          continue;
        }
        if (quote) {
          if (raw[i] === '\\') { out += '  '; i += 2; continue; }
          if (raw[i] === quote) quote = '';
          out += ' '; i += 1; continue;
        }
        if (raw.slice(i, i + 4) === '<!--') { htmlComment = true; out += '    '; i += 4; continue; }
        if (raw.slice(i, i + 2) === '/*') { blockComment = true; out += '  '; i += 2; continue; }
        if (raw.slice(i, i + 2) === '//' || (lang === 'python' && raw[i] === '#')) { out += ' '.repeat(raw.length - i); break; }
        if (raw[i] === '"' || raw[i] === "'" || raw[i] === '`') { quote = raw[i]; out += ' '; i += 1; continue; }
        out += raw[i]; i += 1;
      }
      return out;
    }

    lines.forEach(function (raw, index) {
      var lineNo = index + 1;
      var clean = cleanLine(raw);
      for (var i = 0; i < clean.length; i += 1) {
        if (clean[i] === '{') braceStack.push({ start: lineNo });
        if (clean[i] === '}' && braceStack.length) {
          var brace = braceStack.pop();
          if (brace.start < lineNo) ranges.push({ start: brace.start, end: lineNo, kind: 'brace' });
        }
      }
      if (lang === 'html' || lang === 'xml') {
        var tagPattern = /<\/?([A-Za-z][\w-]*)(?:\s[^>]*)?>/g;
        var match;
        while ((match = tagPattern.exec(clean))) {
          var full = match[0];
          var name = match[1].toLowerCase();
          if (full.slice(1, 2) === '/') {
            for (var h = htmlStack.length - 1; h >= 0; h -= 1) {
              if (htmlStack[h].name === name) {
                var htmlRange = htmlStack.splice(h, 1)[0];
                if (htmlRange.start < lineNo) ranges.push({ start: htmlRange.start, end: lineNo, kind: 'html' });
                break;
              }
            }
          } else if (full.slice(-2) !== '/>' && !voidTags[name]) {
            htmlStack.push({ name: name, start: lineNo });
          }
        }
      }
    });
    ranges.sort(function (a, b) { return a.start - b.start || b.end - a.end; });
    return ranges;
  }

  function buildEditorProjection(state, file, cursor, source) {
    var lines = String(source === undefined ? file.content : source).split('\n');
    var ranges = buildEditorFoldRanges(source === undefined ? file.content : source, file.language);
    var folded = state.editorFolds[file.id] || [];
    var byStart = {};
    ranges.forEach(function (range) { if (!byStart[range.start] || range.end > byStart[range.start].end) byStart[range.start] = range; });
    var problemLines = {};
    state.problems.filter(function (p) { return p.file === file.path; }).forEach(function (p) { problemLines[p.line] = p.severity; });
    var gutter = '';
    var code = '';
    var mode = state.settings.editorLineNumbers || 'absolute';
    var visibleLineMap = [];
    var visibleLines = [];
    var hiddenBy = null;
    lines.forEach(function (line, index) {
      var lineNo = index + 1;
      if (hiddenBy && lineNo <= hiddenBy.end) return;
      hiddenBy = null;
      var range = byStart[lineNo];
      var isFolded = !!range && folded.indexOf(range.start) !== -1;
      if (isFolded) hiddenBy = range;
      visibleLineMap.push(lineNo);
      visibleLines.push(line);
      var rowClass = lineNo === cursor.line && state.settings.editorActiveLine ? ' is-active' : '';
      if (problemLines[lineNo]) rowClass += ' has-problem';
      var marker = problemLines[lineNo] ? '<span class="editor-problem-marker" title="' + C.esc(problemLines[lineNo]) + '">●</span>' : (state.settings.editorGitGutter && lineNo === 1 && file.gitStatus ? '<span class="editor-git-marker is-' + C.esc(file.gitStatus) + '" title="Synthetic Git ' + C.esc(file.gitStatus) + '">▌</span>' : '<span class="editor-marker-space"></span>');
      var fold = range ? '<button type="button" class="editor-fold-toggle" data-action="editor-fold" data-id="' + C.esc(file.id) + '" data-line="' + range.start + '" data-fold-start="' + range.start + '" data-fold-end="' + range.end + '" aria-expanded="' + (!isFolded) + '" aria-label="' + (isFolded ? 'Expand' : 'Collapse') + ' lines ' + range.start + ' to ' + range.end + '">' + Icons.get(isFolded ? 'chevronRight' : 'chevronDown') + '</button>' : '<span class="editor-fold-space"></span>';
      var shown = mode === 'relative' && lineNo !== cursor.line ? Math.abs(lineNo - cursor.line) : lineNo;
      var foldAttrs = range ? ' data-fold-start="' + range.start + '" data-fold-end="' + range.end + '"' : '';
      gutter += '<div class="editor-gutter-row' + rowClass + '" data-line="' + lineNo + '"' + foldAttrs + '><span class="editor-git-slot">' + marker + '</span>' + fold + '<span class="editor-line-number">' + (mode === 'off' ? '' : shown) + '</span></div>';
      code += '<span class="editor-code-line' + rowClass + '" data-line="' + lineNo + '"' + foldAttrs + '>' + C.editorHighlight(line, file.language, { colors: state.settings.editorColorDecorators !== 'off', brackets: state.settings.editorBracketMatching !== false }) + (isFolded ? '<span class="editor-fold-ellipsis" data-action="editor-fold" data-id="' + C.esc(file.id) + '" data-line="' + range.start + '"> … ' + (range.end - range.start) + ' lines</span>' : '') + '</span>' + (lineNo < lines.length ? '\n' : '');
    });
    return { gutter: gutter, code: code, ranges: ranges, lineCount: lines.length, visibleLineMap: visibleLineMap, editableContent: visibleLines.join('\n') };
  }

  function renderFixedEditor(state) {
    var tabHtml = '<div class="tab-bar" role="tablist" aria-label="Editor Tabs">';
    state.openTabs.forEach(function (fid) {
      var file = state.files.find(function (f) { return f.id === fid; });
      if (!file) return;
      var active = state.activeTabId === fid;
      tabHtml += '<div class="tab-item' + (active ? ' is-active' : '') + '" role="tab" aria-selected="' + active + '"><button type="button" class="tab-switch-btn" data-action="switch-tab" data-id="' + C.esc(fid) + '" title="' + C.esc(file.path || file.name) + '">' + Icons.get('file') + '<span class="truncate">' + C.esc(file.name) + '</span>' + ((file.dirty || file.gitStatus === 'M') ? '<span class="tab-dirty-dot" title="' + (file.dirty ? 'Unsaved synthetic changes' : 'Modified') + '"></span>' : '') + '</button><button type="button" class="tab-close" data-action="close-tab" data-id="' + C.esc(fid) + '" aria-label="Close tab ' + C.esc(file.name) + '">' + Icons.get('close') + '</button></div>';
    });
    tabHtml += '</div>';
    var activeFile = state.files.find(function (f) { return f.id === state.activeTabId; });
    if (!activeFile) return tabHtml + '<div class="view-scroll editor-empty"><div class="empty-state"><div>No synthetic file open</div><button type="button" class="btn btn-compact" data-action="open-file" data-id="file-main-rs">Open src/main.rs</button></div></div>';
    var cursor = state.editorCursors[activeFile.id] || { line: 1, column: 1, selectionLength: 0, scrollTop: 0, scrollLeft: 0 };
    var projection = buildEditorProjection(state, activeFile, cursor);
    var symbol = activeFile.content.match(/(?:fn|function|def|class|<h1)[^\n{>(]*/i);
    var breadcrumb = state.settings.editorBreadcrumbs ? '<div class="editor-breadcrumbs"><span>' + C.esc(activeFile.path) + '</span><span class="editor-breadcrumb-separator">›</span><span>' + C.esc(symbol ? symbol[0] : 'document') + '</span></div>' : '';
    return tabHtml + '<div class="editor-toolbar"><span class="synthetic-label">Synthetic buffer · editable preview · no workspace files changed</span><span class="editor-actions"><button type="button" class="btn btn-compact" data-action="save-file" data-id="' + C.esc(activeFile.id) + '">Save</button><button type="button" class="btn btn-compact" data-action="save-all">Save All</button><button type="button" class="icon-btn" data-action="editor-undo" data-id="' + C.esc(activeFile.id) + '" aria-label="Undo">↶</button><button type="button" class="icon-btn" data-action="editor-redo" data-id="' + C.esc(activeFile.id) + '" aria-label="Redo">↷</button></span></div>' + breadcrumb + '<div class="editor-workbench" style="--editor-font-family:' + C.esc(state.settings.editorFontFamily || 'JetBrains Mono') + ';--editor-font-size:' + Number(state.settings.editorFontSize || 13.5) + 'px;--editor-line-height:' + Number(state.settings.editorLineHeight || 22) + 'px;--gutter-digits:' + String(projection.lineCount).length + '"><div class="editor-gutter" aria-hidden="true">' + projection.gutter + '</div><div class="editor-code-scroll" data-action="editor-scroll"><pre class="editor-highlight" aria-hidden="true">' + projection.code + '</pre><textarea class="editor-textarea" spellcheck="false" autocorrect="off" autocapitalize="off" data-action="editor-input" data-file-id="' + C.esc(activeFile.id) + '" data-focus-id="editor-textarea" aria-label="Synthetic editor ' + C.esc(activeFile.path) + '">' + C.esc(activeFile.content) + '</textarea></div></div><div class="editor-status-bar"><span>Ln ' + cursor.line + ', Col ' + cursor.column + (cursor.selectionLength ? ' · ' + cursor.selectionLength + ' selected' : '') + '</span><span>' + (state.settings.editorTabSize || 4) + ' spaces · UTF-8 · LF</span><span>' + C.esc(activeFile.language || 'Plain Text') + ' · Synthetic</span></div>';
  }

  function renderEditor(state) {
    return renderFixedEditor(state);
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
            ((file.dirty || file.gitStatus === 'M') ? '<span class="tab-dirty-dot" title="' + (file.dirty ? 'Unsaved synthetic changes' : 'Modified') + '"></span>' : '') +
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
      bodyHtml = '<div class="editor-toolbar"><span class="synthetic-label">Synthetic editor · no workspace files changed</span><span class="editor-actions"><button type="button" class="btn btn-compact" data-action="save-file" data-id="' + C.esc(activeFile.id) + '">Save</button><button type="button" class="btn btn-compact" data-action="save-all">Save All</button><button type="button" class="icon-btn" data-action="editor-undo" data-id="' + C.esc(activeFile.id) + '" aria-label="Undo">↶</button><button type="button" class="icon-btn" data-action="editor-redo" data-id="' + C.esc(activeFile.id) + '" aria-label="Redo">↷</button></span></div>' +
        '<textarea class="editor-textarea" data-action="editor-input" data-file-id="' + C.esc(activeFile.id) + '" data-focus-id="editor-textarea" aria-label="Synthetic editor ' + C.esc(activeFile.path) + '">' + C.esc(activeFile.content) + '</textarea>';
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

  function getReviewChanges(state, sess) {
    return sess && Array.isArray(sess.changeReview) && sess.changeReview.length ? sess.changeReview : [
      { path: 'src/router.rs', status: 'Modified', additions: 6, deletions: 2, origin: 'Agent', diff: '+ fallback = select_next_model(candidates);\n- fallback = candidates.first();', turn: 'Turn 04', session: sess ? sess.title : 'Synthetic session' },
      { path: 'src/main.rs', status: 'Modified', additions: 2, deletions: 0, origin: 'Pre-existing user change', diff: '+ println!("local-first kernel ready");', turn: 'Turn 04', session: sess ? sess.title : 'Synthetic session' },
      { path: 'docs/README.md', status: 'Added', additions: 12, deletions: 0, origin: 'Agent', diff: '+ # Review notes\n+ Synthetic documentation update.', turn: 'Turn 03', session: sess ? sess.title : 'Synthetic session' },
      { path: 'src/legacy.rs', status: 'Deleted', additions: 0, deletions: 18, origin: 'Agent', diff: '- obsolete fallback branch', turn: 'Turn 02', session: sess ? sess.title : 'Synthetic session' },
      { path: 'src/old_router.rs → src/router.rs', status: 'Renamed', additions: 3, deletions: 3, origin: 'Agent', diff: '- old_router\n+ router', turn: 'Turn 01', session: sess ? sess.title : 'Synthetic session' }
    ];
  }

  function renderReviewDiff(change, viewMode) {
    if (viewMode === 'side-by-side') {
      return '<div class="diff-side-by-side"><pre class="inline-diff diff-before">- ' + C.esc(change.status === 'Added' ? '(empty)' : change.diff.replace(/^\+ /gm, '').replace(/\n- /g, '\n')) + '</pre><pre class="inline-diff diff-after">+ ' + C.esc(change.status === 'Deleted' ? '(empty)' : change.diff) + '</pre></div>';
    }
    return '<pre class="inline-diff">' + C.esc(change.diff) + '</pre>';
  }

  function renderContextInspector(state) {
    var context = state.contextInspector || {};
    if (!context.open) return '';
    var categories = Array.isArray(context.categories) ? context.categories : [];
    var rows = categories.map(function (item) { return '<div class="inspector-row"><span>' + C.esc(item.name) + '</span><span class="tabular">' + item.tokens + ' tok</span><span class="inspector-badge ' + (item.required ? 'is-required' : 'is-optional') + '">' + (item.required ? 'Required' : 'Optional') + '</span></div>'; }).join('');
    var attachments = (context.attachments || []).map(function (item) { return '<div class="inspector-attachment"><span class="truncate">' + C.esc(item.path) + '</span><span class="text-muted mono">' + C.esc(item.revision) + '</span><button type="button" class="btn btn-compact btn-ghost" data-action="context-pin" data-path="' + C.esc(item.path) + '">' + (item.pinned ? 'Pinned' : 'Pin') + '</button><button type="button" class="btn btn-compact btn-ghost" data-action="context-remove" data-path="' + C.esc(item.path) + '">Remove</button></div>'; }).join('');
    return '<details class="agent-inspector" open><summary>Context Inspector <span class="text-muted">' + context.optimizedEstimated + ' / ' + context.modelWindow + ' estimated tok</span></summary><div class="inspector-content"><div class="inspector-metrics"><span>Window <b>' + context.modelWindow + '</b></span><span>Reserved output <b>' + context.reservedOutput + '</b></span><span>Safety margin <b>' + context.safetyMargin + '</b></span><span>Original <b>' + context.originalEstimated + '</b></span><span>Optimized <b>' + context.optimizedEstimated + '</b></span><span>Provider usage <b>' + C.esc(context.providerReported) + '</b></span></div><div class="inspector-section-title">Category breakdown</div>' + rows + '<div class="inspector-section-title">Attachments and revisions</div>' + attachments + '<div class="inspector-warning">' + C.esc(context.warning) + '</div></div></details>';
  }

  function renderPermissionInspector(state) {
    var permission = state.permissionInspector || {};
    if (!permission.open) return '';
    var cancellation = state.cancellation || {};
    return '<details class="agent-inspector" open><summary>Permission &amp; execution controls <span class="inspector-badge is-' + (permission.decision === 'Allow' ? 'allow' : permission.decision === 'Deny' ? 'deny' : 'approval') + '">' + C.esc(permission.decision) + '</span></summary><div class="inspector-content"><div class="permission-grid"><span>Action</span><b>' + C.esc(permission.action) + '</b><span>Target</span><b>' + C.esc(permission.target) + '</b><span>Scope</span><b>' + C.esc(permission.scope) + '</b><span>Expiry</span><b>' + C.esc(permission.expiry) + '</b><span>Reason</span><b>' + C.esc(permission.reason) + '</b></div><div class="approval-strip"><span>Approval: ' + C.esc(permission.approvalStatus) + '</span><button type="button" class="btn btn-primary btn-compact" data-action="approval-approve" ' + (permission.approvalStatus !== 'pending' ? 'disabled' : '') + '>Approve once</button><button type="button" class="btn btn-compact" data-action="approval-deny" ' + (permission.approvalStatus !== 'pending' ? 'disabled' : '') + '>Deny</button></div><div class="inspector-status">' + C.esc(permission.lastAction) + '</div><div class="inspector-status">Cancellation: ' + C.esc(cancellation.state) + ' · ' + C.esc(cancellation.lastAction) + '</div><div class="change-review-item-actions"><button type="button" class="btn btn-compact btn-danger" data-action="agent-cancel">Request cancellation</button><button type="button" class="btn btn-compact btn-ghost" data-action="agent-reconcile">Reconcile unknown outcome</button></div></div></details>';
  }

  function renderAgentWorkspace(state, isPanel) {
    var sess = state.sessions.find(function (s) { return s.id === state.activeSessionId; }) || state.sessions[0];
    var agentStates = [
      'Planning', 'Reading files', 'Editing files', 'Running tools', 'Testing',
      'Waiting approval', 'Rate limited', 'Switching provider', 'Restoring checkpoint',
      'Completed', 'Failed', 'Paused'
    ];
    var activeModel = state.models.find(function (m) { return m.id === (sess ? sess.modelId : state.selectedModelId); });

    var agentHeaderHtml = '<div class="agent-header"><strong>Agents</strong><div class="agent-header-actions"><button type="button" class="btn btn-compact btn-ghost" data-action="new-session">New Agent</button><button type="button" class="icon-btn" data-action="agent-history-toggle" aria-label="Open Agent history" title="History">History</button></div></div>';
    var tabsHtml = '<div class="tab-bar agent-session-tabs" role="tablist" aria-label="Agent Sessions">';
    state.sessions.forEach(function (s) {
      var act = sess && s.id === sess.id;
      tabsHtml +=
        '<div class="tab-item' + (act ? ' is-active' : '') + '" role="tab" aria-selected="' + act + '">' +
          '<button type="button" class="tab-switch-btn" data-action="switch-session" data-id="' + C.esc(s.id) + '" title="' + C.esc(s.title) + '">' +
            Icons.get('agent') +
            '<span class="truncate">' + C.esc(s.title) + '</span>' +
          '</button>' +
          '<button type="button" class="tab-close" data-action="close-session" data-id="' + C.esc(s.id) + '" aria-label="Đóng session ' + C.esc(s.title) + '">' + Icons.get('close') + '</button>' +
        '</div>';
    });
    tabsHtml +=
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

    var stateSelectHtml = '<select class="select select-compact agent-state-select" data-action="agent-state-sim" aria-label="Agent state simulation">' + stateOptions + '</select>';
    var agentMore = '<details class="agent-controls-more"><summary class="icon-btn" aria-label="More Agent controls" title="More Agent controls">...</summary><div class="agent-more-menu">' + stateSelectHtml + pauseControl + resumeControl + agentOverflow + '<button type="button" class="btn btn-compact btn-ghost" data-action="toggle-cli-preview">CLI Preview</button><button type="button" class="btn btn-compact btn-ghost" data-action="toggle-context-inspector">Context</button><button type="button" class="btn btn-compact btn-ghost" data-action="toggle-permission-inspector">Permissions</button></div></details>';
    var cliLines = state.layout && Array.isArray(state.layout.cliPreviewLines) ? state.layout.cliPreviewLines : [];
    var cliPreviewHtml = state.layout && state.layout.cliPreviewOpen
      ? '<section class="cli-preview" aria-label="Synthetic CLI preview"><div class="cli-preview-head"><div><strong>Standalone CLI preview</strong><span class="synthetic-label">Synthetic · no shell execution</span></div><button type="button" class="btn btn-compact btn-ghost" data-action="toggle-cli-preview">Close</button></div><div class="cli-preview-output" role="log" aria-live="polite">' + cliLines.map(function (line) { return '<div>' + C.esc(line) + '</div>'; }).join('') + '</div><form class="cli-preview-form" data-action="cli-submit"><input class="input cli-preview-input" name="cli-command" aria-label="CLI command" placeholder="Type message or /help" autocomplete="off"><button type="submit" class="btn btn-primary btn-compact">Send</button><button type="button" class="btn btn-compact btn-danger" data-action="cli-cancel">Ctrl+C</button></form><div class="cli-preview-hints">/help · /model · /context · /diff · /undo · /resume · /stop · /clear</div></section>'
      : '';
    var controlsHtml =
      '<div class="agent-controls-bar">' +
        '<div class="agent-mode-row" role="group" aria-label="Agent mode">' +
          ['Ask', 'Agent', 'Plan', 'Queue'].map(function (mode) { return '<button type="button" class="segmented-btn' + (state.agentMode === mode ? ' is-active' : '') + '" data-action="agent-mode" data-id="' + mode + '">' + mode + '</button>'; }).join('') +
        '</div>' +
        '<div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;min-width:0">' +
          '' +
          '<select class="select select-compact agent-model-select" data-action="agent-model-select" aria-label="Chọn Model cho Agent">' + modelOptions + '</select>' +
        '</div>' +
        '<div style="display:flex;align-items:center;gap:4px;flex-wrap:wrap">' +
          stopControl +
          agentMore +
        '</div>' +
      '</div>';

    var composerModeHtml = '<div class="composer-mode-row" role="group" aria-label="Agent mode">' + ['Ask', 'Agent', 'Plan', 'Queue'].map(function (mode) { return '<button type="button" class="segmented-btn"' + (state.agentMode === mode ? ' aria-pressed="true"' : ' aria-pressed="false"') + ' data-action="agent-mode" data-id="' + mode + '">' + mode + '</button>'; }).join('') + '</div><select class="select select-compact composer-mode-select" data-action="agent-mode-select" aria-label="Agent mode">' + ['Ask', 'Agent', 'Plan', 'Queue'].map(function (mode) { return '<option value="' + mode + '"' + (state.agentMode === mode ? ' selected' : '') + '>' + mode + '</option>'; }).join('') + '</select>';
    var composerModelHtml = '<select class="select select-compact agent-model-select" data-action="agent-model-select" aria-label="Model for Agent">' + modelOptions + '</select>';
    var messages = sess && Array.isArray(sess.messages) && sess.messages.length ? sess.messages : [
      { role: 'user', text: 'Synthetic prompt: review the local-first router flow.' },
      { role: 'assistant', text: 'Synthetic response: I found a bounded fallback path and prepared a reviewable change.', tool: 'Read 2 files · analyzed routing state', toolDetail: 'Synthetic tool activity; no filesystem or provider call.' }
    ];
    var conversationHtml = '<div class="agent-conversation" aria-label="Conversation history">' + messages.map(function (message) {
      var role = message.role === 'user' ? 'user' : 'assistant';
      return '<article class="conversation-message is-' + role + (message.streaming ? ' is-streaming' : '') + '"><div class="conversation-role">' + (role === 'user' ? 'You' : 'Assistant') + (message.streaming ? ' · streaming' : '') + '</div><div class="conversation-text">' + C.esc(message.text) + '</div>' + (message.tool ? '<details class="tool-activity"><summary>' + C.esc(message.tool) + '</summary><div class="tool-activity-detail">' + C.esc(message.toolDetail || 'Synthetic tool activity') + '</div></details>' : '') + '</article>';
    }).join('') + '</div>';

    var planItems = sess && Array.isArray(sess.steps) ? sess.steps.slice(0, 4) : [];
    var planHtml = planItems.length ? '<details class="conversation-plan"><summary><span>Plan</span><span class="text-muted">' + planItems.length + ' steps</span></summary><div class="plan-list">' + planItems.map(function (step) { return '<div class="plan-row"><span class="plan-check ' + (step.state === 'Completed' ? 'is-done' : '') + '">' + (step.state === 'Completed' ? '✓' : '○') + '</span><span class="truncate">' + C.esc(step.title) + '</span><span class="text-muted mono">' + C.esc(step.state) + '</span></div>'; }).join('') + '</div></details>' : '';
    var reviewChanges = getReviewChanges(state, sess);
    var reviewHtml = '<section class="change-review-card" aria-label="Changed files"><div class="change-review-head"><div><span class="section-title">Changed files</span><span class="synthetic-label">Synthetic execution review</span></div><div class="change-review-actions"><button type="button" class="btn btn-compact" data-action="review-changes">Review Changes</button><button type="button" class="btn btn-compact btn-ghost" data-action="undo-change">Undo turn</button></div></div><div class="change-review-list">' + reviewChanges.map(function (change) {
      var originClass = change.origin === 'Agent' ? 'agent' : 'user';
      return '<details class="change-review-item"><summary><span class="mono truncate">' + C.esc(change.path) + '</span><span class="change-stats"><span class="change-add">+' + change.additions + '</span><span class="change-del">-' + change.deletions + '</span><span class="change-origin is-' + originClass + '">' + C.esc(change.origin) + '</span><span class="change-status">' + C.esc(change.status) + '</span></span></summary><pre class="inline-diff">' + C.esc(change.diff) + '</pre><div class="change-review-item-actions"><button type="button" class="btn btn-compact" data-action="open-file" data-id="file-router-rs">Open in Editor</button><button type="button" class="btn btn-compact btn-ghost" data-action="undo-file" data-origin="' + originClass + '" data-path="' + C.esc(change.path) + '">Undo file</button></div></details>';
    }).join('') + '</div><div class="git-review-meta"><span>Working tree: 2 modified</span><span>Staged: 0</span><span>Commits: unchanged</span><span>Remote: disconnected</span><span>No commit or push performed</span></div></section>';

    var sessionHistoryHtml = '<details class="session-history"><summary>Session history <span class="text-muted">(' + state.sessions.length + ')</span></summary><div class="session-history-list">' + state.sessions.map(function (item) { return '<div class="session-history-item"><button type="button" class="session-history-open" data-action="agent-history" data-id="' + C.esc(item.id) + '"><span class="truncate">' + C.esc(item.title) + '</span><span class="text-muted">' + C.esc(item.status) + '</span></button><button type="button" class="icon-btn" data-action="rename-session" data-id="' + C.esc(item.id) + '" aria-label="Rename session">✎</button><button type="button" class="icon-btn" data-action="agent-retry" data-id="' + C.esc(item.id) + '" aria-label="Retry session">↻</button></div>'; }).join('') + '</div></details>';

    var pendingHtml = sess && Array.isArray(sess.pendingPrompts) && sess.pendingPrompts.length ? '<div class="pending-followups" aria-live="polite"><span class="text-muted">Queued follow-ups:</span> ' + sess.pendingPrompts.map(function (prompt) { return '<span class="pending-followup">' + C.esc(prompt) + '</span>'; }).join('') + '</div>' : '';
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
              '<div class="timeline-meta">' +
                C.badge(step.state, tone) +
                '<span class="tabular text-muted nowrap">' + C.esc(step.duration) + ' · ' + step.tokens + ' tok</span>' +
              '</div>' +
              '<div class="timeline-title"><span class="timeline-title-text" title="' + C.esc(step.title) + '">' + C.esc(step.title) + '</span></div>' +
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
      ? '<details class="agent-summary">' +
          '<summary class="agent-summary-summary"><span class="text-muted">Checkpoint:</span> <span class="mono text-primary">' + C.esc(sess.checkpointId) + '</span><span class="text-muted"> · Details</span></summary>' +
          '<div class="agent-summary-details">' +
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
        '</div></details>'
      : '';

    var composerBusy = sess && ['Planning', 'Reading files', 'Editing files', 'Running tools', 'Testing', 'Switching provider', 'Waiting approval'].indexOf(sess.status) !== -1;
    var composerStop = composerBusy ? '<button type="button" class="icon-btn composer-stop" data-action="agent-stop" aria-label="Stop Agent" title="Stop Agent">' + Icons.get('stop') + '</button>' : '';
    var composerHtml =
      '<div class="agent-composer-wrap">' +
        '<form class="agent-composer" data-action="agent-submit">' +
          '<div class="composer-context-chips" aria-label="Attached context"><span class="context-chip" title="router.rs · revision rev-a13f · 610 estimated tokens">router.rs <button type="button" class="context-chip-remove" data-action="agent-context-remove" data-path="src/router.rs" aria-label="Remove router.rs context">×</button></span><button type="button" class="context-chip context-chip-action" data-action="agent-mention" aria-label="Add context">+ Context</button></div>' +
          '<textarea class="composer-input" id="agent-prompt-input" data-focus-id="agent-prompt-input" rows="2" placeholder="Ask Orbit anything about your code..." aria-label="Conversation message">' + C.esc((state.layout.agentPromptDrafts && sess && state.layout.agentPromptDrafts[sess.id]) || '') + '</textarea>' +
          '<div class="composer-footer">' + composerModeHtml + composerModelHtml +
            '<div class="composer-context-actions"><button type="button" class="icon-btn" data-action="agent-attach" aria-label="Attach synthetic context" title="Attach synthetic context">＋</button></div>' +
            '<details class="composer-actions-overflow">' +
              '<summary class="icon-btn" aria-label="More composer actions" title="More composer actions">⋯</summary>' +
              '<div class="composer-overflow-menu">' +
                '<button type="button" class="btn btn-compact" data-action="agent-add-queue">Add to Queue</button>' +
                '<button type="button" class="btn btn-compact" data-action="agent-restore-ckpt">Restore Checkpoint</button>' +
              '</div>' +
            '</details>' +
            composerStop +
            '<button type="submit" class="icon-btn composer-submit" aria-label="Send message" title="Send message">' + Icons.get('arrowUp') + '</button>' +
          '</div>' +
        '</form>' +
      '</div>';

    return '<div class="agent-body">' + agentHeaderHtml + tabsHtml + sessionHistoryHtml + controlsHtml + cliPreviewHtml + renderContextInspector(state) + renderPermissionInspector(state) + '<div class="agent-conversation-scroll">' + conversationHtml + planHtml + pendingHtml + timelineHtml + reviewHtml + summaryHtml + '</div><div class="agent-companion-row" aria-label="Orb companion"></div>' + composerHtml + '</div>';
  }

  function renderChangeReviewWorkspace(state) {
    var sess = state.sessions.find(function (s) { return s.id === state.activeSessionId; }) || state.sessions[0];
    var review = state.review || { viewMode: 'unified', selectedPath: '', stagedPaths: [], executionLog: [] };
    var changes = getReviewChanges(state, sess);
    var selected = changes.find(function (change) { return change.path === review.selectedPath; }) || changes[0];
    var viewMode = review.viewMode === 'side-by-side' ? 'side-by-side' : 'unified';
    var staged = Array.isArray(review.stagedPaths) ? review.stagedPaths : [];
    var fileNav = changes.map(function (change) {
      var active = selected && selected.path === change.path;
      return '<button type="button" class="review-file-nav' + (active ? ' is-active' : '') + '" data-action="review-select-file" data-path="' + C.esc(change.path) + '"><span class="change-status">' + C.esc(change.status) + '</span><span class="truncate">' + C.esc(change.path) + '</span><span class="change-origin is-' + (change.origin === 'Agent' ? 'agent' : 'user') + '">' + C.esc(change.origin === 'Agent' ? 'Agent' : 'User') + '</span></button>';
    }).join('');
    var grouped = changes.reduce(function (groups, change) {
      var key = change.session + ' · ' + change.turn;
      groups[key] = groups[key] || [];
      groups[key].push(change);
      return groups;
    }, {});
    var groupedHtml = Object.keys(grouped).map(function (key) { return '<section class="review-turn-group"><h3>' + C.esc(key) + '</h3>' + grouped[key].map(function (change) { return '<span class="review-group-file">' + C.esc(change.path) + '</span>'; }).join('') + '</section>'; }).join('');
    var log = Array.isArray(review.executionLog) ? review.executionLog : [];
    var logHtml = log.map(function (entry) { return '<li class="execution-log-' + C.esc(entry.level) + '"><span>' + C.esc(entry.level) + '</span> ' + C.esc(entry.text) + '</li>'; }).join('');
    var commitHtml = review.commitPending
      ? '<div class="review-confirmation" role="alert"><span>Confirm synthetic commit? No Git operation will occur.</span><button type="button" class="btn btn-primary btn-compact" data-action="review-confirm-commit">Confirm</button><button type="button" class="btn btn-compact" data-action="review-cancel-commit">Cancel</button></div>'
      : '<button type="button" class="btn btn-compact" data-action="review-request-commit">Simulate Commit</button>';
    return '<section class="review-workspace" aria-label="Code Review Workspace">' +
      '<header class="review-workspace-head"><div><div class="section-title">Code Review</div><span class="synthetic-label">Synthetic data · no filesystem or Git operation</span></div><div class="review-workspace-actions"><button type="button" class="btn btn-compact" data-action="review-open-agent">Back to Conversation</button>' + commitHtml + '</div></header>' +
      '<div class="review-toolbar"><div class="segmented-control" role="group" aria-label="Diff view"><button type="button" class="segmented-btn' + (viewMode === 'unified' ? ' is-active' : '') + '" data-action="review-view-mode" data-id="unified">Unified</button><button type="button" class="segmented-btn' + (viewMode === 'side-by-side' ? ' is-active' : '') + '" data-action="review-view-mode" data-id="side-by-side">Side-by-side</button></div><span class="text-muted">' + changes.length + ' changed files · ' + staged.length + ' staged (synthetic)</span></div>' +
      '<div class="review-workspace-grid"><aside class="review-file-list" aria-label="Changed files"><h2>Changed files</h2>' + fileNav + '</aside><main class="review-diff-pane"><div class="review-diff-head"><div><h2>' + C.esc(selected.path) + '</h2><span class="change-origin is-' + (selected.origin === 'Agent' ? 'agent' : 'user') + '">' + C.esc(selected.origin) + '</span><span class="change-status">' + C.esc(selected.status) + ' · +' + selected.additions + ' / -' + selected.deletions + '</span></div><div class="change-review-item-actions"><button type="button" class="btn btn-compact" data-action="open-file" data-id="file-router-rs">Open in Editor</button><button type="button" class="btn btn-compact" data-action="review-keep-file">Keep changes</button><button type="button" class="btn btn-compact btn-ghost" data-action="review-undo-file" data-path="' + C.esc(selected.path) + '" data-origin="' + (selected.origin === 'Agent' ? 'agent' : 'user') + '">Undo file</button></div></div>' + renderReviewDiff(selected, viewMode) + '<div class="review-diff-foot"><button type="button" class="btn btn-compact" data-action="review-stage-file" data-path="' + C.esc(selected.path) + '">' + (staged.indexOf(selected.path) === -1 ? 'Simulate Stage' : 'Simulate Unstage') + '</button><span class="text-muted">Keep changes does not stage or commit.</span></div></main></div>' +
      '<div class="review-lower-grid"><section class="review-turn-groups"><h2>Conversation turns</h2>' + groupedHtml + '</section><section class="execution-log"><h2>Execution log</h2><ul>' + logHtml + '</ul><div class="git-separation"><span>Working tree: ' + changes.length + ' synthetic changes</span><span>Staged: ' + staged.length + '</span><span>Local commits: unchanged</span><span>Remote: disconnected</span></div></section></div>' +
      '<div class="review-status-line" aria-live="polite">' + C.esc(review.lastAction || 'Synthetic review loaded') + '</div></section>';
  }

  return {
    renderWelcome: renderWelcome,
    renderExplorerTree: renderExplorerTree,
    renderExplorerContextMenu: renderExplorerContextMenu,
    renderEditor: renderEditor,
    renderEditorProjection: function (state, fileId, source, cursor) {
      var file = state.files.find(function (item) { return item.id === fileId; });
      if (!file) return { gutter: '', code: '', ranges: [], lineCount: 0 };
      return buildEditorProjection(state, file, cursor || { line: 1, column: 1 }, source);
    },
    renderBottomPanel: renderBottomPanel,
    renderAgentWorkspace: renderAgentWorkspace,
    renderChangeReviewWorkspace: renderChangeReviewWorkspace
  };
})();
