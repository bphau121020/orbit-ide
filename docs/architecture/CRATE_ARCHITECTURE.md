# CRATE_ARCHITECTURE — ARCH-002

## REBUILD-004 verification status

The reconstructed native workspace now has the verified dependency direction `orbit_core -> orbit_models`, `orbit_tasks`, and `orbit_agent -> orbit_core/orbit_models/orbit_tasks`. `orbit_agent` is the recovery coordination sink; models and tasks do not depend on it. The actual boundary is covered by 28 cross-crate behavior tests. No event bus, persistence layer, provider adapter or dependency cycle was added.

## 1. Nguyên tắc

- Ít crate, ít abstraction, dependency direction rõ ràng.
- Không circular dependencies.
- Không viết lại editor, terminal, LSP, Git, Tree-sitter, GPUI hoặc agent runtime nếu có thể tái sử dụng.
- Không tự ý thêm third-party dependency khi upstream đã có giải pháp phù hợp.
- Mỗi crate có responsibility, public interface, internal modules, upstream dependency, Orbit dependency, async boundary, state ownership, error handling, persistence ownership, test strategy, integration points.

## 2. Cấu trúc crate đề xuất

| Crate | Responsibility | Public interface | Internal modules | Upstream dep | Orbit dep | Async boundary | State ownership | Persistence | Test strategy |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| orbit_core | Entry point, app init, shell wiring | `orbit_core::init(cx)` | `main.rs`, `app.rs`, `shell.rs` | gpui, zed (workspace) | orbit_ui, orbit_ai | GPUI async task | App lifecycle state | None | Static review |
| orbit_ai | Unified AI Gateway, provider abstraction | `orbit_ai::Gateway`, `orbit_ai::send_request` | `gateway.rs`, `provider.rs`, `stream.rs` | language_models, http_client | orbit_models, orbit_store | Background task (tokio-like via gpui_tokio) | Gateway session state | orbit_store (quota, observations) | Mock provider tests |
| orbit_models | Model registry, capabilities, metadata | `orbit_models::Registry`, `orbit_models::ModelInfo` | `registry.rs`, `model.rs`, `capability.rs` | language_models | None | None | Read-only registry after load | orbit_store (model metadata) | Unit test (mock data) |
| orbit_agent | Agent session lifecycle, tool calling | `orbit_agent::Session`, `orbit_agent::run_tool` | `session.rs`, `tool.rs`, `mcp.rs`, `checkpoint.rs` | agent, acp_thread, acp_tools, context_server | orbit_ai, orbit_store, orbit_tasks | Background task | Agent session state | orbit_store (session, checkpoints) | Mock tool tests |
| orbit_tasks | Sequential task queue, scheduler | `orbit_tasks::Queue`, `orbit_tasks::submit` | `queue.rs`, `scheduler.rs`, `task.rs`, `state.rs` | None | orbit_agent, orbit_store | Bounded channel | Queue state, task states | orbit_store (task queue) | Scheduler unit tests |
| orbit_store | Local persistence (SQLite/JSON) | `orbit_store::Store`, `orbit_store::transaction` | `store.rs`, `schema.rs`, `migration.rs` | db, sqlez | None | Blocking IO on background thread | None | Owner (SQLite/JSON) | Integration test (fixture DB) |
| orbit_ui | Custom Orbit panels & components | `orbit_ui::ModelTable`, `orbit_ui::OrbCompanion` | `model_table.rs`, `orb_companion.rs`, `task_board.rs`, `provider_panel.rs` | gpui, ui, component | orbit_ai, orbit_models, orbit_tasks | UI event task | UI component state | None | Widget static review |

## 3. Hướng dependency

```
orbit_core -> orbit_ui, orbit_ai, orbit_agent, orbit_tasks, orbit_store
orbit_ai -> orbit_models, orbit_store
orbit_agent -> orbit_core, orbit_models, orbit_tasks
orbit_tasks -> (none Orbit)
orbit_store -> (none Orbit)
orbit_ui -> orbit_ai, orbit_models, orbit_tasks
orbit_models -> (none Orbit)
```

## 4. Async boundaries

- GPUI main thread: UI render, input, shell events.
- Background task (gpui_tokio / tokio): network provider calls, agent tool execution, DB IO.
- Bounded channels giữa UI và background để tránh block UI thread.
- Cancellation propagate từ UI -> background task.

## 5. Error handling

- Upstream API (anyhow, thiserror từ Zed) giữ nguyên.
- Orbit API: `anyhow::Result` cho public interface, `thiserror` cho domain error cụ thể (ProviderUnavailable, QuotaExceeded, ToolRejected, CheckpointCorrupt).
- Không swallow error silently; log cục bộ (không gửi telemetry ra ngoài).

## 6. Unverified assumptions (Estimated / Not tested)

- Crate boundaries chưa compile thử (máy công ty thiếu toolchain).
- Tương thích version giữa orbit crates và Zed workspace chưa verify bằng cargo metadata.
- db/sqlez API chưa deep inspect từ source local (cần kiểm tra trong ARCH-002 follow-up nếu cần).
