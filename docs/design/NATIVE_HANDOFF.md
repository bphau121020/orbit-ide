# Orbit IDE — Native Implementation Handoff

Tài liệu này mô tả hợp đồng UI/UX và trạng thái để chuyển giao sang giai đoạn nghiên cứu kiến trúc Rust/Zed (`ARCH-001` trở đi). **Không giả định HTML/CSS ánh xạ trực tiếp sang GPUI** và **không chốt kiến trúc module Rust trước khi nghiên cứu source Zed**.

## 1. Application Shell Hierarchy & Layout Constraints

| Vùng | Vai trò | Kích thước (px) | Hành vi Resize / Collapse |
| :--- | :--- | :--- | :--- |
| `TitleBar` | Workspace title, Palette trigger, Layout toggles | Height `38` (fixed) | Fixed |
| `ActivityBar` | Global navigation (6 top + 3 bottom) | Width `44` (fixed) | Fixed |
| `Sidebar` | Contextual Explorer / Search | Default `240`, Min `180`, Max `420` | Resize (chuột + phím), double-click reset, `Ctrl+B` collapse/restore |
| `MainStage` | Multi-tab Editor hoặc Full View (9 views) | `flex: 1`, Min width `260` | Tự co giãn; đóng/mở/chuyển tab |
| `BottomPanel` | Terminal / Problems / Git Status | Default `200`, Min `120`, Max `480` | Resize (chuột + phím), double-click reset, `` Ctrl+` `` collapse/restore |
| `AgentPanel` | Multi-session Agent Timeline & Composer (radius `10px`) | Default `360`, Min `280`, Max `640` | Resize (chuột + phím), double-click reset, `Ctrl+Shift+A` collapse/restore |
| `StatusBar` | Branch, Zero Cost Lock, Active Task, Model, Telemetry | Height `26` (fixed) | Click segment mở view tương ứng |
| `CommandPalette` | Global modal overlay (radius `12px`) | Width `620`, top offset `68` | `Ctrl+K` / `Ctrl+Shift+P`, `Esc` đóng & khôi phục focus |

## 2. Design Token & Component Mapping Contract

- Native theme engine phải đọc hoặc ánh xạ trực tiếp từ `docs/design/DESIGN_TOKENS.json` v1.2.0 (`Monolith Refined — Soft Precision`):
  - Surfaces: `canvas #141416`, `surface #19191C`, `elevated #1F1F22`, `interactive #27272B`.
  - Borders: `default #303035`, `interactive #737373`, `focus #E4E4E7`.
  - Text: `primary #E4E4E7`, `secondary #A1A1AA`, `muted #92929C`, `disabled #5C5C66`.
  - Status: `success #4ADE80`, `warning #FBBF24`, `error #F87171`, `info #60A5FA`.
  - Typography: UI `"Inter Variable", Inter, "Segoe UI Variable", "Segoe UI", system-ui` (`20/14/12/13/12.5/11.5px`), Mono `"JetBrains Mono", "Cascadia Code", Consolas` (`13.5px` editor, `12.5px` terminal, `12px` telemetry `tabular-nums`) với `fontScale` (`0.9–1.5`).
  - Radius: `4/6/8/10/12px` (editor shell phẳng `0px`).
  - Motion: `80–180ms` (`press 80ms`, `hover 100ms`, `tab 120ms`, `dropdown 140ms`, `tooltip 150ms`, `palette 160ms`, `modal 180ms`), bắt buộc đưa về `0ms` khi `reducedMotion` bật hoặc OS `prefers-reduced-motion`.
  - Text overflow contract: single-line ellipsis + tooltip cho file/tab/model; `overflow-wrap` cho URL/path/error; không truncate thông điệp lỗi quan trọng.
- Shared UI Components cần triển khai ở tầng UI toolkit đích: `Button (Primary/Secondary/Ghost/Danger)`, `Input`, `Select`, `Badge (với dot/icon + text)`, `Switch`, `DataTable (tabular-nums)`, `SimpleBar/Sparkline (tĩnh)`, `Modal (focus trap)`, `ActivityTimeline`, `TaskBoard (Kanban + List)`.
- Toàn bộ component bắt buộc cài đủ 4 trạng thái bất đồng bộ/biên: `Loading`, `Empty`, `Error`, `Disabled`.

## 3. Keyboard Interactions & Accessibility Contract

- Focus ring (`#EDEDED`) hiển thị rõ khi điều hướng bằng bàn phím.
- Không truyền tải trạng thái chỉ bằng màu sắc (luôn kèm text label hoặc icon).
- `F6` / `Shift+F6` luân chuyển các vùng chính; phím mũi tên trong tree/table/palette/timeline; `Alt+Up/Down` reorder task trong `Queued`; `Arrow` trên `separator` resize panel.
- Modal (`CommandPalette`, `Create/Edit Task`, `Approval`) phải trap focus và trả focus về phần tử kích hoạt khi đóng.

## 4. State Ownership, Sync & Event Contracts

| Domain State | Nguồn sự thật (Production đích) | Đồng bộ liên view | Persistence |
| :--- | :--- | :--- | :--- |
| Layout & UI Prefs | UI Shell State | Title bar, Panels, Settings | Local workspace/app config |
| Active Model & Policy | AI Gateway / Router State | Model Intelligence, Agent Panel, Status Bar | Local config |
| Provider Health & Quota | Provider Manager Runtime | Providers, Model Availability, Observatory, Status Bar | Local config (KHÔNG lưu plain-text API key vào JSON thường; dùng OS credential store) |
| Task Queue & Dependencies | Local Task Engine (SQLite/JSON) | Task Workspace, Agent Workspace, Status Bar | Persistent queue state |
| Agent Sessions & Checkpoints | Agent Runtime | Agent Panel, Timeline, Observatory | Local checkpoint log |

**Event Contracts cốt lõi**:
- `ProviderStatusChanged(providerId, enabled, status)` -> tính lại `model.effectiveAvailability` và fallback `activeModel` nếu model hiện tại mất khả dụng.
- `ZeroCostLockToggled(enabled)` -> chặn model `freeEligible == false` khỏi Auto-select và Manual-select.
- `TaskStateChanged(taskId, newState)` -> kiểm tra cycle (DFS), cập nhật `Blocked`/`Queued` của task phụ thuộc và kích hoạt task tiếp theo nếu `sequentialQueue == true`.
- `RateLimited(modelId)` -> tạo checkpoint -> `RouteSwitched(from, to)` -> ghi `FailoverEvent` vào Observatory.

## 5. Phân tách Prototype vs Native Implementation

| Nhóm | Nội dung |
| :--- | :--- |
| **UI behavior giữ nguyên** | Bố cục 7 vùng, 10 màn hình, bảng màu Monolith v1.1.0, Activity Timeline collapsed mặc định, Trust tags (`Confirmed/Estimated/Unknown/Stale`), Sequential Queue (max 1 Running), Keyboard shortcuts & focus restoration. |
| **Prototype-only behavior** | Nút `Simulate Failover Scenario`, dropdown mô phỏng 12 trạng thái Agent, modal mở thư mục bằng nhập text, `Test Connection` kiểm tra chuỗi endpoint giả lập. |
| **Mock data thay bằng Real Backend** | File tree & code editor (thay bằng Zed buffer/FS), Terminal & Git status (thay bằng PTY/libgit2 hoặc git CLI), Provider API & Quota headers, Coding benchmark feed, Credential storage (thay bằng Windows Credential Manager / keyring). |
| **Chờ nghiên cứu Zed/GPUI (`ARCH-001`)** | Cách tích hợp hoặc tham khảo Zed workspace/editor/GPUI; cấu trúc pane/dock trong GPUI; cơ chế lưu trữ local state (SQLite vs JSON); kiến trúc process/async runtime cho AI Gateway & MCP client. |
## NATIVE-UI-MAPPING-001 — CORE-002 native GPUI implementation map

Phần này là mapping tĩnh cho baseline Monolith Fluid Experience v1.3.0 đã được duyệt; không thay đổi route, token hay interaction.

| Surface | Native GPUI mapping và evidence | Reuse/adapt/new; owner | Acceptance |
|---|---|---|---|
| Welcome & Projects | `workspace::Workspace`, project open APIs | ADAPT shell; `project`/`workspace` | recent/open/missing path và empty state |
| Main Editor | `editor::Editor`, `workspace::Pane`, `terminal_view::TerminalView`, `git_ui`, language/LSP crates | REUSE; native editor owner | buffer/tab/terminal/Git/LSP giữ nguyên |
| Agent Workspace | `agent_ui::AgentPanel`, thread views | ADAPT; Orbit session/timeline read model | multi-session, 12 state, queue, approval/cancel |
| Model Intelligence | GPUI list/table primitives | NEW Orbit view; `ModelRegistry`/routing/quota | 4 modes, trust/source, Zero Cost Lock |
| AI Observatory | GPUI cards/table/sparkline primitives | NEW Orbit view; Observatory/usage/performance read model | tok/s, TTFT, quota, failover history |
| Task Workspace | `workspace::Panel`/dock primitives | NEW Orbit board/list; `TaskQueue`/`SequentialScheduler` | dependency guard, max 1 Running, reorder |
| Provider Manager | native controls/table | NEW Orbit view; registry/quota/policy | 6 providers, masked credential, health/error |
| Skills & MCP | native table/detail/switch | NEW Orbit view; permission/policy read model | Unavailable/On-demand visible; no grant from untrusted content |
| Settings | `settings` and keymap infrastructure | ADAPT; Orbit settings groups | search/defaults/font scale/reduced motion/EN-VI |
| Command Palette overlay | `command_palette::CommandPalette::toggle`, `ModalView`, `Focusable` | REUSE/adapt directly | Ctrl+K/Ctrl+Shift+P, arrows/Enter/Esc, restore focus |
| Notification Center overlay | `workspace::notifications::Notifications`, toast layer | ADAPT presentation; event bus | dedupe, DND presentation-only, max 3 toast, error persistent |

Chín route là Welcome & Projects, Main Editor, Agent Workspace, Model Intelligence, AI Observatory, Task Workspace, Provider Manager, Skills & MCP và Settings. Command Palette/Notification Center là overlay dùng chung. Workspace modes là Coding, Agent, Management, Focus; `workspace::Workspace`, `workspace::dock::PanelSizeState`, `toggle_dock`, `toggle_sidebar`, `toggle_panel_focus` giữ shell/resize, còn mode picker mới chỉ đổi visibility/pinning theo `project_id + workspace_mode`.

`gpui::Focusable`, `FocusHandle`, `Window::focus` và keymap hiện hữu phục vụ F6/Shift+F6, arrows, Alt+Up/Down, focus trap/restore. `DESIGN_TOKENS.json` là nguồn chuẩn cho surface/border/status, UI/mono typography, spacing/radius, font scale 0.9–1.5; reduced motion hoặc OS preference đưa motion về 0 ms. Orb là SVG local/static, các state idle/working/waiting approval/success/error/sleep chỉ tiêu thụ event state và luôn có static fallback. Accessibility dùng accessible name, label non-color, visible focus, tooltip overflow; localization resource table đổi EN/VI nhưng giữ technical identifiers.

GPUI main thread sở hữu entity/render/focus/input; worker sở hữu coordinator/scheduler/gateway/model/context/recovery và gửi bounded typed snapshots qua `UiEventSink`/event bridge còn thiếu. Read models gồm `orbit_tasks::QueueReadModel`, Orbit models Observatory/usage/quota, cùng `DomainCoordinator`, `ContextAssembler`, checkpoint/journal/recovery summaries; view không gọi provider/tool execution trực tiếp.

CORE-002 order sau native baseline/startup-safety gates: (1) M0 identity/local-first; (2) shell, tokens, modes, localization, bridge; (3) routes, overlays, focus/a11y/notifications; (4) preserve/adapt editor/terminal/project/Git/LSP; (5) Agent/Orb/model/observatory/queue/provider; (6) persistence/restart/permission boundary; (7) route, reduced-motion, EN/VI, memory/runtime acceptance. Evidence inspected: `workspace/src/{workspace,dock,notifications}.rs`, `gpui/src/window.rs`, `command_palette/src/command_palette.rs`, `editor/src/editor.rs`, `terminal_view/src/terminal_view.rs`, `agent_ui/src/agent_panel.rs` and Orbit domain files. Native route shell, read-model adapters, GPUI bridge, durable UI state and restart approval generation remain blockers.

## UI-005 v1.3.0 Implementation Notes

- Native shell nên sở hữu workspace layout store theo `project_id + workspace_mode`; không đóng session chỉ vì panel bị collapse.
- Notification Center cần một event bus dùng chung cho task completion, failover, provider error, quota reset, settings saved, test result và approval required.
- Orb chỉ là consumer của event bus, không gọi model/API; renderer cần dừng animation khi window hidden hoặc reduced motion.
- Model detail và task overflow phải giữ keyboard path tương đương click path.
- Prototype dùng `localStorage` để mô phỏng; native implementation không được coi đây là storage contract cuối cùng.

## UI-005-FIX Notes

- Native localization nên giữ `language` ở user/workspace preferences và cập nhật label qua resource table, không dịch technical identifiers.
- Notification scheduler phải lưu deadline còn lại khi pause bởi hover/focus và hủy timer khi dismiss/unmount.
- Agent composer draft cần thuộc session/workspace state để không mất khi layout rerender hoặc chuyển mode.
## UI-008 — Native code review mapping

Reuse/adapt the pinned Zed `git_ui` status/history views, diff editor/buffer presentation and `editor::Editor` navigation for the future review workspace. Orbit owns only the read-model adapter: session/turn grouping, Agent versus pre-existing user origin, revision/conflict metadata, scoped undo eligibility, execution-log provenance and explicit synthetic/real evidence labels.

The native workspace should provide changed-file navigation, unified/side-by-side presentation, added/modified/deleted/renamed badges, expandable execution log and separate working-tree/staged/local-history/remote sections. Keep changes is not staging. Stage/unstage/commit controls require explicit confirmation and must be wired only after the real Git boundary is approved; disconnected remote status must remain usable without login. Preserve the UI-007 conversation session when opening/closing review and keep keyboard focus on the originating control.
## UI-010 — Context Inspector and Agent Controls mapping

Native mapping must consume existing domain read models only: `ContextAssembler`, `ContextSelection`, `ContextTokenUsage`, `ContextHandoff`, `ContextBudgetMetadata`, checkpoint/recovery summaries, `ToolPermissionEngine`, `PermissionDecision`, `PermissionReason`, `ApprovalId`/`ApprovalReceipt`, `LocalFirstPolicy`, `CancellationState`, `DomainCoordinator` and `ModelRegistry`. The GPUI layer may render category/token/revision/approval/cancellation state but cannot create permission, quota or context policy.

Use progressive disclosure in the adapted `agent_ui::AgentPanel` for Context Inspector and permission controls. Required instructions and unresolved tool outcomes remain pinned; optional attachments can be removed or pinned with revision indicators. Provider-reported usage is a separate field from estimate. Native implementation must show smaller-window/insufficient-budget warnings, Allow/RequireApproval/Deny, expiry/replay/mismatch rejection, cancellation pending and OutcomeUnknown reconciliation without claiming backend capabilities not evidenced by the listed symbols.
## UI-010-HOTFIX — Layout and notification boundary

Prototype root-cause evidence: the shell already uses `100dvh` and `workspace-body`/`main-column` flex containment, but `agent-panel` lacked an explicit cross-axis `min-height: 0`; Agent content also lacked one dedicated scroll owner while timeline/review siblings competed with the composer. Native GPUI mapping must preserve the same ownership: shell/status/header fixed, one conversation viewport scrollable, composer fixed and bounded, terminal panel consuming only its allocated layout height.

Notification Center remains an application-level event/read model. The native toolbar owns only a compact bell/unread affordance; notification preferences and DND belong to Settings > Notifications. Toast/popover placement must not cover the composer or rely on physical screen/taskbar dimensions. Browser acceptance remains required at 1280x720, 1440x900, 1920x1080, resize/maximized, taskbar visible, DPI/font scaling 100/125/150/200%, long conversation, multiline composer, terminal open/closed and EN/VI overflow.
## UI-011 — Monolith v2.0 native visual mapping

The v2 visual layer preserves the existing native ownership map: GPUI shell/layout/focus owns presentation, Zed editor/terminal/project/Git/LSP remain reused surfaces, and Orbit Agent/Context/Permission/Review read models remain bounded projections. Native implementation should use the same token roles (`canvas`, `surface`, `border`, `text`, `status`, signature accent), Inter-equivalent conversational typography and JetBrains Mono for technical surfaces; no web-only blur, animation or CSS gradient dependency is required.

The Agent panel remains conversation-first with one scroll owner, fixed composer and compact Orb area. Code Review, CLI preview, Context Inspector, notifications, Model Intelligence, Observatory, Task Board, Provider Manager, Skills & MCP and Settings adapt the same flat surface/border/radius language. `DRAFT_PENDING_VISUAL_APPROVAL` is the only v2 status; browser visual, responsive, DPI, keyboard and reduced-motion evidence remains required before native CORE-002 mapping can be promoted.
## UI-011 additional native composition mapping

The v2 Agent composition is now explicit: session tabs and New Agent remain at the top; mode/model are primary controls; state, failover, CLI preview, Context Inspector and Permission controls are secondary overflow actions; plan checklist, assistant/tool activity, changed-files review and recovery summary live in one conversation scroll owner; composer and status remain fixed. Native GPUI should map this to `agent_ui::AgentPanel`/thread views plus bounded Orbit read models, preserving focus return and keyboard order.

The visual system is a role-based token mapping, not a web-only theme: `#080809` canvas, `#101012` sidebar, `#18181A` surface, `#242427` border, `#E4E4E7` primary text, `#92929C` secondary text, signature gradient only as a restrained accent. No full-window blur, animated background, duplicated notification/DND controls or dashboard-style metric wall is part of the native target.
## UI-011-FIX — Premium Agentic UX mapping

Native GPUI composition update: Agent panel defaults toward 30–32% on large workspaces with user resizing retained; `AgentPanel` owns an explicit Agents header, compact session tabs, New Agent/History actions, composer mode/model controls, one conversation scroll owner, inline plan/tool activity and fixed send/stop composer. Context/revision details remain inspector/tooltip data, not noisy chips. Orb is hosted in the Agent-associated area, never the terminal surface.

The native target removes empty execution placeholders and redundant controls while preserving `SequentialScheduler`, session history, approval/recovery, change ownership/conflict blocking, notification bell and Settings-owned DND. This is a presentation mapping only; no new domain capability is claimed.

## UI-011-FIX-03 — Functional resizable workspace mapping

The prototype splitter contract is now pointer-driven: pointer capture, pointerup/pointercancel/lost-pointer cleanup, direct visual sizing during drag and one durable layout commit at completion. Sidebar, Agent and bottom-panel bounds are available-workspace aware; keyboard arrows and double-click defaults remain supported. Native GPUI should map this to existing `workspace::dock::PanelSizeState`/panel resize ownership, preserve per-project/workspace-mode dimensions, clamp after viewport changes and keep the Agent composer/Orb row inside the panel allocation.

## UI-011-FIX-04 — Adaptive Agent panel mapping

The Agent composer must size from its panel allocation, not viewport media alone. Preserve segmented Ask/Agent/Plan/Queue controls when wide; map to one accessible mode selector below the narrow container threshold, while retaining model, draft, context-chip and send/stop state. Changed-file rows must wrap or disclose details without losing filename, diff counts or ownership. Native GPUI should keep one bounded composer grid, no horizontal overflow, and the existing direct splitter visual path with durable commit only after drag completion.

## IDE-CORE-001 — Complete IDE capability handoff

The native baseline is a Zed IDE first. Reuse `workspace::Workspace`/`Pane`/`PaneGroup`/`Dock`, `editor::Editor`/`Buffer`/selection and split modules, `project::Project`/`WorktreeStore`/`BufferStore`/`LspStore`, `terminal_view::TerminalView`/`TerminalPanel`, `git::GitStore` plus `git_ui`, `diagnostics`, `debugger_ui`/DAP, `command_palette`/`file_finder`, and `settings`/`KeymapFile`. Orbit owns only integration adapters, read models, local-first policy, permission revalidation and AI context projection.

The prototype tree/editor/terminal/Problems/Git and settings surfaces are synthetic coverage only. Native acceptance must prove file mutation and save lifecycle, editor editing/clipboard/multi-cursor/splits, search/replace, terminal process boundaries, real Git operations with explicit confirmation, LSP lifecycle, debugger/DAP, extension/workspace restore and keymap conflict handling. Source presence is not runtime evidence.

Implementation order after M0 startup safety: native shell/workspace/project restore; filesystem/worktree actions plus save/dirty/buffer and tabs/splits; editor input/clipboard/search/Quick Open/keymap; terminal and Problems; Git; LSP; debugger/extensions/settings; Orbit context read adapters and permission checks; then full keyboard, accessibility, corruption, restart and resource-bound acceptance.

## IDE-CORE-002-PREVIEW — Prototype interaction boundary

The prototype adds a synthetic Explorer command surface and editable buffer projection only. Native GPUI should reuse the existing project/worktree/editor/pane and command-palette action routing: Explorer events become typed project operations, editor changes remain buffer-owned with dirty/save/undo state, and Agent context receives revision-bound read references. Context menus, inline names and confirmation prompts are presentation adapters; they must not bypass tool permission, durable intent, path validation or real execution boundaries.
## IDE-CORE-003-PREVIEW — Professional code editor mapping

Prototype scope is synthetic only: `prototype/js/components.js::editorHighlight` is a bounded lexical presentation layer; it never parses, executes or writes workspace files. `prototype/js/views-core.js::renderProfessionalEditor` composes tabs, breadcrumbs, gutter markers, bounded fold presentation, mirror highlighting, editable textarea and `Ln/Col` status. `prototype/js/state.js::editorCursors`, `editorFolds`, `setEditorCursor` and silent `updateFileContent` preserve per-file view state without a full application render on caret/type updates. `prototype/js/mock-data.js` supplies Rust, HTML, CSS, TypeScript, JSON, Python, Markdown and plaintext fixtures.

| Capability | Local Zed evidence | Prototype ownership | Classification | Native acceptance |
| :--- | :--- | :--- | :--- | :--- |
| Syntax/semantic highlighting | `native/crates/language/src/syntax_map.rs`, `language.rs`; `native/crates/editor/src/semantic_tokens.rs` | Bounded mirror tokens only | ADAPT | Use pinned language registry/tree-sitter and semantic tokens; no Rust lexical port |
| Line numbers/gutter/active line | `native/crates/editor/src/element.rs`, `editor_settings.rs`; `native/crates/theme/src/default_colors.rs` | Dynamic synthetic gutter, Git/problem markers | ADAPT | Absolute/relative/off, diagnostics, Git gutter and current-line behavior |
| Indent/bracket guides | `native/crates/editor/src/indent_guides.rs`, `highlight_matching_bracket.rs`, `bracket_colorization.rs` | Bounded settings and bracket presentation | ADAPT | Indentation, matching/unmatched and rainbow behavior from native settings |
| Folding | `native/crates/editor/src/folding_ranges.rs`, `fold.rs`, `display_map/fold_map.rs` | Synthetic bounded fold presentation | ADAPT | Native fold ranges preserve cursor, scroll and source mapping |
| Colors/decorators | `native/crates/editor/src/document_colors.rs`; `language/src/diagnostic.rs` | Validated CSS color swatches and diagnostic underline | ADAPT | Native document-color providers, diagnostics and code actions |
| Git gutter/blame | `native/crates/editor/src/git.rs`, `editor/src/git/blame.rs` | Synthetic M/A markers only; inline blame native-only | ADAPT | Real worktree diff/blame ownership and no synthetic claim |
| Breadcrumbs/symbols/inlays | `native/crates/editor/src/document_symbols.rs`, `inlays.rs`, `code_lens.rs` | First-symbol breadcrumb heuristic | ADAPT | Native outline, inlay hints and code lens read models |
| Settings | `native/crates/settings/src/vscode_import.rs` (`cursor_blink`, `cursor_shape`, line numbers, folding, guides, bracket colorization, blame, font); `native/crates/editor/src/editor_settings.rs` | Functional synthetic editor controls plus native-only labels | ADAPT | Persist settings through pinned settings/keymap infrastructure |

The prototype must remain clearly labelled synthetic. Native implementation inherits Zed editor/language/theme/settings components and the existing GPUI event bridge; it must not promote prototype tokens, lexical output, fake diagnostics, Git state or buffer persistence into native capability evidence. Japanese IME, clipboard, large-buffer performance, real LSP, real Git, native folding and DPI behavior remain HOME_MODE verification debt.
- IDE-CORE-003-PREVIEW-FIX-01 mapping: browser renderer now calculates exact brace/HTML fold ranges after stripping strings/comments, projects visible lines with a source-line map and preserves edits against the authoritative synthetic buffer. Gutter and code rows share the same projection; caret entering a folded range is clamped to its fold start. Native implementation must continue to use Zed `folding_ranges.rs`/`fold.rs`/`display_map/fold_map.rs` and native buffer/display-map mapping rather than porting this lexical parser.
- Confirmed prototype root causes fixed: `syncEditorPresentation` no longer replaces row structure with flat highlighting; fixed-length fold hiding and text glyph controls are gone from the active renderer; textarea spellcheck/autocorrect/autocapitalize are disabled. `white-space` handling removes anonymous newline line boxes so code/gutter bounding boxes remain aligned. This remains synthetic and not evidence for native IME, clipboard, large-buffer, DPI or accessibility behavior.
