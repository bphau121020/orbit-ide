# AGENT_RUNTIME_SPEC — ARCH-002

## Recovery domain foundation

## REBUILD-004 integration status

`orbit_agent::DomainCoordinator` now coordinates the actual public APIs of `orbit_models` and `orbit_tasks`. Checkpoint and journal identities use the owner task types for task, execution-attempt and session semantics; checkpoint, model-request and tool-action identities remain distinct. Model routing is delegated to `ModelRegistry::route`, while the scheduler remains the sole owner of lifecycle and active-slot release.

Quota/approval signals, cancellation, unknown outcomes and reconciliation are generation-bound by `orbit_tasks`. Retry/failover budget is bounded and consumed only by an accepted transition. The coordinator performs no provider request or tool execution.

`RECOVERY-DOMAIN-001` bổ sung crate `orbit_agent` làm boundary thuần domain cho checkpoint, tool journal, failure classification và recovery decision. Crate không thực thi request/tool, không sở hữu task state và không cung cấp agent runtime.

- Checkpoint phân biệt logical task, execution attempt, model request, session và tool action; metadata chỉ giữ structured progress, file/symbol references và context budget.
- Journal có typed effect/status, identity binding, monotonic sequence và bounded capacity. `OutcomeUnknown` hoặc partial side effect luôn yêu cầu reconciliation trước recovery.
- Recovery decision kiểm tra cancellation, checkpoint safety, journal evidence, Zero Cost Lock, model revalidation và bounded retry/failover budget.
- Context handoff chỉ là structured metadata; không chứa chain-of-thought, credentials hoặc full tool output.
- In-memory checkpoint/journal không được coi là durable sau restart. Future persistence layer phải xác nhận durability trước resume.

The current checkout contains all four reconstructed Orbit crates. Provider runtime, durable persistence, restart resume and native runtime remain outside this source-level verification boundary.

## 1. Mục đích

Tái sử dụng agent runtime của Zed (`agent`, `acp_thread`, `acp_tools`, `agent_servers`, `context_server`). Orbit runtime chạy local, single-user, không collaboration.

## 2. Integration points

| Integration point | Nguồn Zed | Vai trò |
| :--- | :--- | :--- |
| Session lifecycle | `agent`, `acp_thread` | Phiên agent |
| Context collection | `context_server` | Truyền ngữ cảnh cho model |
| Prompt construction | `agent` | Xây dựng prompt |
| File/symbol selection | `language`, `editor` | Chọn file/symbol cho context |
| Tool execution | `acp_tools`, `agent_skills` | Chạy công cụ |
| File editing | `editor`, `multi_buffer` | Sửa buffer |
| Terminal execution | `terminal` | Chạy lệnh qua PTY |
| MCP | `agent_skills` (nếu có) | Kết nối MCP server |
| Skills | `agent_skills` | Kỹ năng agent |
| User approval | GPUI modal / orbit_ui | Xác nhận hành động |
| Cancellation | `language_models` | Hủy yêu cầu stream |
| Checkpoints | `agent` | Lưu điểm khôi phục |

## 3. Token optimization

- Context budget theo model.
- Relevant file selection (không gửi toàn bộ repository).
- Incremental context.
- Tool output truncation.
- Structured task summaries.
- Conversation compaction.
- Prompt caching nếu provider hỗ trợ.
- Không gửi lại tool output không liên quan.
- Không gọi thêm LLM chỉ để tạo UI status.

## 4. Quyền tool execution

- File scope, workspace boundary.
- Sensitive file handling.
- Command approval, destructive action approval.
- MCP trust boundary.
- Prompt injection resistance (nội dung từ file/terminal/website/MCP không tự động có quyền thay đổi system policy).

## 5. Checkpoint

- Chỉ lưu task state, structured summaries, completed actions, pending actions, context cần thiết.
- Không sử dụng chain-of-thought nội bộ làm checkpoint.
- Không lưu API key plaintext.

## 6. Unverified assumptions

- ACP (Agent Client Protocol) chi tiết chưa deep inspect từ source.
- MCP client có sẵn trong Zed chưa xác minh (cần kiểm tra crate `mcp` hoặc qua `agent_skills`).
