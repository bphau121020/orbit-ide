window.Orbit = window.Orbit || {};

window.Orbit.MockData = {
  projects: [
    { id: 'proj-orbit', name: 'orbit_ide', path: 'D:\\projects\\orbit_ide', branch: 'main', lastOpened: '2 phút trước', status: 'Ready' },
    { id: 'proj-core', name: 'orbit_gateway_rs', path: 'D:\\projects\\orbit_gateway_rs', branch: 'feat/router', lastOpened: '2 ngày trước', status: 'Ready' },
    { id: 'proj-bench', name: 'local_eval_runner', path: 'D:\\archive\\local_eval_runner', branch: 'main', lastOpened: '14 ngày trước', status: 'Missing' }
  ],
  files: [
    {
      id: 'dir-src',
      name: 'src',
      type: 'folder',
      parentId: null,
      children: ['file-main-rs', 'file-router-rs', 'file-queue-rs', 'file-page-html', 'file-theme-css', 'file-agent-ts', 'file-script-py', 'file-notes-txt']
    },
    {
      id: 'dir-docs',
      name: 'docs',
      type: 'folder',
      parentId: null,
      children: ['file-status-md', 'file-tokens-json']
    },
    {
      id: 'file-main-rs',
      name: 'main.rs',
      path: 'src/main.rs',
      type: 'file',
      parentId: 'dir-src',
      gitStatus: 'M',
      language: 'rust',
      content: 'use orbit_core::gateway::{GatewayRouter, RoutingMode};\nuse orbit_core::queue::TaskQueue;\n\npub fn bootstrap_ide() {\n    let mut router = GatewayRouter::new(RoutingMode::Auto);\n    router.enforce_zero_cost_lock(true);\n    let queue = TaskQueue::sequential();\n    println!("Orbit IDE local-first kernel ready: {}", queue.len());\n}'
    },
    {
      id: 'file-router-rs',
      name: 'router.rs',
      path: 'src/router.rs',
      type: 'file',
      parentId: 'dir-src',
      gitStatus: 'M',
      language: 'rust',
      content: 'pub enum FailoverReason {\n    RateLimited,\n    Timeout,\n    QuotaExhausted,\n}\n\npub fn select_next_model(candidates: &[&str], zero_cost: bool) -> Option<&str> {\n    if zero_cost {\n        return candidates.iter().copied().find(|m| !m.contains("paid"));\n    }\n    candidates.first().copied()\n}'
    },
    {
      id: 'file-queue-rs',
      name: 'queue.rs',
      path: 'src/queue.rs',
      type: 'file',
      parentId: 'dir-src',
      gitStatus: 'A',
      language: 'rust',
      content: 'pub struct TaskNode {\n    pub id: &\'static str,\n    pub priority: u8,\n    pub blocked_by: Option<&\'static str>,\n}\n\npub fn can_start(node: &TaskNode, completed: &[&str]) -> bool {\n    match node.blocked_by {\n        Some(dep) => completed.contains(&dep),\n        None => true,\n    }\n}'
    },
    {
      id: 'file-page-html', name: 'page.html', path: 'src/page.html', type: 'file', parentId: 'dir-src', gitStatus: 'A', language: 'html',
      content: '<main class="orb-shell">\n  <h1>Orbit <span>Agent</span></h1>\n  <button data-state="ready">Start session</button>\n</main>'
    },
    {
      id: 'file-theme-css', name: 'theme.css', path: 'src/theme.css', type: 'file', parentId: 'dir-src', gitStatus: 'M', language: 'css',
      content: ':root {\n  --canvas: #09090B;\n  --accent: rgb(56, 189, 248);\n}\n\n.orb-shell {\n  color: #E4E4E7;\n  background: var(--canvas);\n}'
    },
    {
      id: 'file-agent-ts', name: 'agent.ts', path: 'src/agent.ts', type: 'file', parentId: 'dir-src', gitStatus: 'M', language: 'typescript',
      content: 'type Session = { id: string; active: boolean };\n\nexport function start(session: Session): string {\n  return `session:${session.id}`;\n}'
    },
    {
      id: 'file-script-py', name: 'script.py', path: 'src/script.py', type: 'file', parentId: 'dir-src', gitStatus: '', language: 'python',
      content: 'def summarize(items):\n    """Bounded synthetic helper."""\n    return [item.strip() for item in items if item]\n\nprint(summarize(["Orbit", "Agent"]))'
    },
    {
      id: 'file-notes-txt', name: 'notes.txt', path: 'src/notes.txt', type: 'file', parentId: 'dir-src', gitStatus: '', language: 'plaintext',
      content: 'Orbit synthetic editor fixture\nPlain text remains readable and editable.\nNo workspace file is changed.'
    },
    {
      id: 'file-status-md',
      name: 'STATUS.md',
      path: 'docs/STATUS.md',
      type: 'file',
      parentId: 'dir-docs',
      gitStatus: '',
      language: 'markdown',
      content: '# Orbit IDE Status\n\n- Current: UI-002 Interactive Prototype\n- Direction: Monolith — Pure Utility\n- Execution Mode: Sequential Task Queue'
    },
    {
      id: 'file-tokens-json',
      name: 'DESIGN_TOKENS.json',
      path: 'docs/design/DESIGN_TOKENS.json',
      type: 'file',
      parentId: 'dir-docs',
      gitStatus: '',
      language: 'json',
      content: '{\n  "canvas": "#090909",\n  "surface": "#101010",\n  "elevated": "#171717",\n  "interactive": "#202020",\n  "textMuted": "#8A8A8A"\n}'
    }
  ],
  problems: [
    { file: 'src/router.rs', line: 11, severity: 'Warning', code: 'W014', message: 'Fallback list chứa model có trạng thái dữ liệu Stale' },
    { file: 'src/queue.rs', line: 8, severity: 'Info', code: 'I002', message: 'Sequential mode đang bật (tối đa 1 task Running)' }
  ],
  terminalLines: [
    { tab: 'shell', text: '$ orbit-cli status --local\nWorkspace: D:\\projects\\orbit_ide (branch: main)\nGateway: Local Mock Mode | Zero Cost Lock: ACTIVE\nTask Queue: Sequential (1 Running, 2 Queued, 1 Blocked)' },
    { tab: 'gateway', text: '[21:40:10] Router initialized in Auto mode\n[21:41:12] Provider health check: 5 Connected, 1 Warning\n[21:42:05] Checkpoint ckpt-101 saved locally' }
  ],
  providers: [
    { id: 'agnes', name: 'Agnes AI', status: 'Connected', enabled: true, endpoint: 'https://api.agnes.local/v1', credentialMask: '••••9a1c', hasCredential: true, quotaStatus: '78% còn lại', quotaRemaining: 78, resetTime: '04:00 UTC' },
    { id: 'clinepass', name: 'ClinePass', status: 'Connected', enabled: true, endpoint: 'https://gateway.clinepass.local/v1', credentialMask: '••••44e2', hasCredential: true, quotaStatus: '45% còn lại', quotaRemaining: 45, resetTime: '00:00 UTC' },
    { id: 'groq', name: 'Groq', status: 'Connected', enabled: true, endpoint: 'https://api.groq.com/openai/v1', credentialMask: '••••7f3b', hasCredential: true, quotaStatus: '64% còn lại', quotaRemaining: 64, resetTime: '02:30 UTC' },
    { id: 'opencode-go', name: 'OpenCode Go', status: 'Warning', enabled: true, endpoint: 'https://go.opencode.local/v1', credentialMask: '••••12d0', hasCredential: true, quotaStatus: 'Unknown', quotaRemaining: null, resetTime: null },
    { id: 'opencode-zen', name: 'OpenCode Zen', status: 'Connected', enabled: true, endpoint: 'https://zen.opencode.local/v1', credentialMask: '••••88c4', hasCredential: true, quotaStatus: '91% còn lại', quotaRemaining: 91, resetTime: '06:00 UTC' },
    { id: 'openrouter', name: 'OpenRouter', status: 'Connected', enabled: true, endpoint: 'https://openrouter.ai/api/v1', credentialMask: '••••30fa', hasCredential: true, quotaStatus: '0% (Free cap)', quotaRemaining: 0, resetTime: '12:00 UTC' }
  ],
  models: [
    { id: 'qwen3-coder-groq', name: 'Qwen3-Coder-32B', providerId: 'groq', codingScore: 74.2, benchmarkSource: 'SWE-Bench Verified', updatedAt: '2026-12-08', trust: 'confirmed', tokPerSec: 94, ttftMs: 280, quotaRemaining: 64, resetTime: '02:30 UTC', contextWindow: '128K', toolCalling: true, freeEligible: true, baseAvailability: 'Ready' },
    { id: 'deepseek-r1-zen', name: 'DeepSeek-V3.2-Zen', providerId: 'opencode-zen', codingScore: 77.8, benchmarkSource: 'LiveCodeBench', updatedAt: '2026-12-08', trust: 'confirmed', tokPerSec: 68, ttftMs: 410, quotaRemaining: 91, resetTime: '06:00 UTC', contextWindow: '160K', toolCalling: true, freeEligible: true, baseAvailability: 'Ready' },
    { id: 'agnes-coder-fast', name: 'Agnes-Coder-Lite', providerId: 'agnes', codingScore: 71.5, benchmarkSource: 'EvalPlus Local', updatedAt: '2026-12-07', trust: 'confirmed', tokPerSec: 112, ttftMs: 210, quotaRemaining: 78, resetTime: '04:00 UTC', contextWindow: '64K', toolCalling: true, freeEligible: true, baseAvailability: 'Ready' },
    { id: 'cline-pro-sonnet', name: 'Cline-Sonnet-Pro', providerId: 'clinepass', codingScore: 81.4, benchmarkSource: 'SWE-Bench Verified', updatedAt: '2026-12-08', trust: 'confirmed', tokPerSec: 52, ttftMs: 520, quotaRemaining: 45, resetTime: '00:00 UTC', contextWindow: '200K', toolCalling: true, freeEligible: false, baseAvailability: 'Ready' },
    { id: 'opencode-go-mini', name: 'Go-Coder-Mini', providerId: 'opencode-go', codingScore: 63.0, benchmarkSource: 'Estimated Suite', updatedAt: '2026-11-29', trust: 'stale', tokPerSec: 75, ttftMs: 390, quotaRemaining: null, resetTime: null, contextWindow: '64K', toolCalling: true, freeEligible: true, baseAvailability: 'Degraded' },
    { id: 'or-llama-free', name: 'Llama-3.3-70B:free', providerId: 'openrouter', codingScore: 66.8, benchmarkSource: 'Aider Polyglot', updatedAt: '2026-12-06', trust: 'confirmed', tokPerSec: 58, ttftMs: 490, quotaRemaining: 0, resetTime: '12:00 UTC', contextWindow: '128K', toolCalling: true, freeEligible: true, baseAvailability: 'Exhausted' },
    { id: 'or-unknown-exp', name: 'Orbit-Exp-Preview', providerId: 'openrouter', codingScore: null, benchmarkSource: 'Unknown', updatedAt: null, trust: 'unknown', tokPerSec: null, ttftMs: null, quotaRemaining: null, resetTime: null, contextWindow: '32K', toolCalling: false, freeEligible: false, baseAvailability: 'Degraded' }
  ],
  tasks: [
    { id: 'T-101', title: 'Đồng bộ Design Tokens v1.1', state: 'Done', priority: 'P0', dependencies: [], modelId: 'deepseek-r1-zen', sessionId: 'sess-0', description: 'Cập nhật Text Muted #8A8A8A và Border Interactive #737373.' },
    { id: 'T-102', title: 'Xây dựng Router Failover Prototype', state: 'Running', priority: 'P0', dependencies: ['T-101'], modelId: 'qwen3-coder-groq', sessionId: 'sess-1', description: 'Mô phỏng rate limit -> checkpoint -> switching provider.' },
    { id: 'T-103', title: 'Kiểm tra Sequential Queue Guards', state: 'Queued', priority: 'P1', dependencies: [], modelId: 'agnes-coder-fast', sessionId: 'sess-2', description: 'Đảm bảo tối đa 1 task Running và hỗ trợ reorder bằng bàn phím.' },
    { id: 'T-104', title: 'Tích hợp Observatory SVG Sparkline', state: 'Blocked', priority: 'P1', dependencies: ['T-102'], modelId: 'deepseek-r1-zen', sessionId: null, description: 'Bị chặn bởi T-102 cho đến khi T-102 chuyển sang Done.' },
    { id: 'T-105', title: 'Rà soát Focus Trap Command Palette', state: 'Review', priority: 'P2', dependencies: ['T-101'], modelId: 'qwen3-coder-groq', sessionId: null, description: 'Kiểm tra trả focus về nút mở sau khi nhấn Esc.' },
    { id: 'T-106', title: 'Bổ sung Shortcut Settings Search', state: 'Backlog', priority: 'P3', dependencies: [], modelId: null, sessionId: null, description: 'Lọc danh mục cấu hình theo từ khóa.' },
    { id: 'T-107', title: 'Đồng bộ Quota từ OpenRouter Free', state: 'Failed', priority: 'P2', dependencies: [], modelId: 'or-llama-free', sessionId: null, description: 'Lỗi 429: Quota remaining = 0%, cần Retry hoặc đổi model.' }
  ],
  sessions: [
    {
      id: 'sess-1',
      title: 'T-102 Failover Run',
      taskId: 'T-102',
      status: 'Editing files',
      modelId: 'qwen3-coder-groq',
      checkpointId: 'ckpt-102a',
      fileChanges: ['src/router.rs (+24/-4)', 'src/main.rs (+6/-2)'],
      tokensIn: 1840,
      tokensOut: 620,
      durationSec: 4.2,
      testResults: '8 Passed / 0 Failed',
      blocker: 'Không có',
      steps: [
        { id: 'st-1', state: 'Planning', title: 'Lập kế hoạch chỉnh sửa gateway router', target: 'src/router.rs', duration: '0.5s', tokens: 320, reasoning: 'Phân tích nhánh xử lý HTTP 429 và điều kiện Zero Cost Lock.', toolOutput: 'Plan: 1) Đọc router.rs 2) Thêm checkpoint hook 3) Chạy unit check.', reasoningOpen: false, outputOpen: false },
        { id: 'st-2', state: 'Reading files', title: 'Đọc file cấu hình và router', target: '2 files', duration: '0.3s', tokens: 540, reasoning: 'Xác định signature của select_next_model.', toolOutput: 'Read src/router.rs (14 lines), src/main.rs (9 lines).', reasoningOpen: false, outputOpen: false },
        { id: 'st-3', state: 'Editing files', title: 'Cập nhật fallback logic trong router.rs', target: '+24/-4', duration: '1.4s', tokens: 980, reasoning: 'Ưu tiên model còn quota > 0 và thỏa mãn freeEligible khi khóa bật.', toolOutput: 'Applied patch to src/router.rs and src/main.rs.', reasoningOpen: false, outputOpen: false },
        { id: 'st-4', state: 'Waiting approval', title: 'Xác nhận lưu checkpoint trước khi chạy kiểm thử', target: 'ckpt-102a', duration: '—', tokens: 0, reasoning: 'Chờ Product Owner duyệt bước ghi checkpoint cục bộ.', toolOutput: 'Pending local approval for checkpoint write.', reasoningOpen: false, outputOpen: false }
      ]
    },
    {
      id: 'sess-2',
      title: 'T-103 Queue Audit',
      taskId: 'T-103',
      status: 'Paused',
      modelId: 'agnes-coder-fast',
      checkpointId: 'ckpt-103a',
      fileChanges: ['src/queue.rs (+12/-0)'],
      tokensIn: 910,
      tokensOut: 280,
      durationSec: 1.9,
      testResults: 'Chưa chạy',
      blocker: 'Đang chờ T-102 hoàn tất (Sequential Queue)',
      steps: [
        { id: 'st-21', state: 'Planning', title: 'Kiểm tra ràng buộc dependency', target: 'src/queue.rs', duration: '0.4s', tokens: 290, reasoning: 'Đảm bảo task bị blocked không thể khởi chạy.', toolOutput: 'Checked dependency graph.', reasoningOpen: false, outputOpen: false },
        { id: 'st-22', state: 'Paused', title: 'Tạm dừng chờ lượt trong Sequential Queue', target: 'Queue #1', duration: '1.5s', tokens: 620, reasoning: 'Tối đa 1 task Running tại một thời điểm.', toolOutput: 'Paused cleanly at ckpt-103a.', reasoningOpen: false, outputOpen: false }
      ]
    }
  ],
  observatory: {
    tokPerSec: 84,
    ttftMs: 295,
    tokensIn: 14280,
    tokensOut: 4960,
    contextUsedPct: 42,
    cacheHitPct: 64,
    successRatePct: 96,
    taskEfficiency: '1.4k tok/task',
    sparkline: [52, 61, 58, 74, 69, 88, 79, 84],
    failoverHistory: [
      { time: '21:18:04', from: 'Llama-3.3-70B:free', to: 'Qwen3-Coder-32B', reason: 'Quota 0% (429)', checkpoint: 'ckpt-098', outcome: 'Recovered' },
      { time: '21:29:41', from: 'Go-Coder-Mini', to: 'DeepSeek-V3.2-Zen', reason: 'Timeout > 15s', checkpoint: 'ckpt-100', outcome: 'Recovered' }
    ]
  },
  skillsAndMcp: [
    { id: 'sk-superpowers', name: 'superpowers', kind: 'Skill', status: 'Installed', enabled: true, onDemand: false, sourceType: 'Project Env (Real)', description: 'Workflow phát triển có cấu trúc: brainstorming, planning, TDD, debugging.' },
    { id: 'sk-uiux', name: 'ui-ux-pro-max', kind: 'Skill', status: 'Installed', enabled: true, onDemand: false, sourceType: 'Project Env (Real)', description: 'Hệ thống UI/UX, typography, WCAG 2.1 AA contrast và component architecture.' },
    { id: 'sk-karpathy', name: 'Karpathy Skills', kind: 'Skill', status: 'Unavailable', enabled: false, onDemand: false, sourceType: 'Project Env (Missing)', description: 'Chưa được cài đặt trong môi trường cục bộ; giữ nguyên theo quy tắc không tự cài.' },
    { id: 'sk-taste', name: 'Taste Skill', kind: 'Skill', status: 'Unavailable', enabled: false, onDemand: false, sourceType: 'Project Env (Missing)', description: 'Chưa cài đặt trong môi trường cục bộ; không phải dependency bắt buộc cho UI-002.' },
    { id: 'sk-anthropic', name: 'Anthropic Skills', kind: 'Skill', status: 'Unavailable', enabled: false, onDemand: false, sourceType: 'Project Env (Missing)', description: 'Chưa cài đặt trong môi trường cục bộ.' },
    { id: 'mcp-context7', name: 'context7', kind: 'MCP', status: 'Installed', mcpState: 'Connected', enabled: true, onDemand: false, sourceType: 'MCP Server (Mock Status)', description: 'Tra cứu tài liệu thư viện/SDK (resolve-library-id, query-docs).' },
    { id: 'mcp-playwright', name: 'playwright', kind: 'MCP', status: 'Installed', mcpState: 'Lazy (On-demand)', enabled: true, onDemand: true, sourceType: 'MCP Server (Mock Status)', description: 'Kiểm thử tương tác UI và accessibility snapshot trên trình duyệt.' },
    { id: 'mcp-devtools', name: 'chrome-devtools', kind: 'MCP', status: 'Installed', mcpState: 'Disconnected', enabled: false, onDemand: true, sourceType: 'MCP Server (Mock Status)', description: 'Phân tích lỗi console, DOM và hiệu năng khi cần thiết.' }
  ],
  defaultSettings: {
    fontScale: 1,
    reducedMotion: false,
    editorTabSize: 4,
    editorWordWrap: false,
    editorFontFamily: 'JetBrains Mono',
    editorFontSize: 13.5,
    editorLineHeight: 22,
    editorLineNumbers: 'absolute',
    editorActiveLine: true,
    editorCursorShape: 'line',
    editorCursorBlink: true,
    editorSyntaxTheme: 'Monolith Dark',
    editorRainbowIndent: true,
    editorBracketMatching: true,
    editorColorDecorators: 'swatches',
    editorFolding: true,
    editorBreadcrumbs: true,
    editorGitGutter: true,
    editorInlineBlame: false,
    editorRenderWhitespace: false,
    autoCheckpoint: true,
    collapseOutputByDefault: true,
    routingMode: 'Auto',
    zeroCostLock: true,
    autoFailover: true,
    compactContext: true,
    maxContextPct: 80,
    providerTimeoutSec: 30,
    onDemandMcpLoading: true,
    maxTimelineSteps: 50,
    sequentialQueue: true
  }
};
