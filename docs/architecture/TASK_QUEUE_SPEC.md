# TASK_QUEUE_SPEC — ARCH-002

## REBUILD-003 verification status

`orbit_tasks` đã được reconstructed trong full workspace và pass targeted check/test/fmt/clippy bằng pinned toolchain. Implementation giữ task state private, lifecycle transition typed, iterative cycle detection, single active slot trong một scheduler instance, generation-bound approval/quota signals, cancellation/reconciliation safety và bounded queue read model.

REBUILD-004 đã nối `orbit_agent::DomainCoordinator` với public scheduler API. Agent không duplicate lifecycle state; model switch giữ task/attempt, network retry dùng network-attempt riêng, và slot chỉ release qua scheduler terminal transition đã validate.

Task engine không thực thi agent/provider request, không gọi network, không persistence hoặc background polling. Integration boundary với `orbit_agent` đã verify ở domain level; native runtime vẫn chưa chạy.

## 1. Mục đích

Sequential task queue cho Orbit agent, tối đa 1 coding task active tại một thời điểm.

## 2. Task lifecycle

| State | Mô tả |
| :--- | :--- |
| BACKLOG | Task đang chờ |
| READY | Sẵn sàng chạy |
| RUNNING | Đang chạy (tối đa 1) |
| WAITING_APPROVAL | Chờ duyệt người dùng |
| WAITING_QUOTA | Chờ quota/provider |
| PAUSED | Tạm dừng theo yêu cầu người dùng |
| FAILED | Thất bại |
| COMPLETED | Hoàn thành |
| CANCELLED | Đã hủy |

## 3. Xác định

- Task dependencies, priority, scheduling policy, session ownership.
- Manual pause/resume, cancellation, retry.
- Checkpoint recovery, persistence.
- Kanban/list projection, restart behavior.

## 4. Phân biệt

- Task state (queue) vs agent request state (streaming/calling).
- UI không trực tiếp quyết định business state.
- Không tự chạy lại task có external side effect chưa xác định sau restart.
- Nếu kết quả tool execution không xác định -> reconciliation hoặc user approval, không tự động chạy lại.

## 5. Failover & Recovery

State machine: Active request -> Streaming -> Rate limited -> Quota exhausted -> Provider unavailable -> Timeout -> Cancellation -> Checkpoint saved -> Model switching -> Resuming -> Waiting for user -> Completed -> Failed.

- Request identity, attempt identity, checkpoint boundary.
- Partial response handling, tool execution journal.
- Recovery semantics, duplicate action prevention, retry safety.
- Không giả định provider hỗ trợ resume streaming.
- Không replay terminal command hoặc file mutation đã thực hiện nếu chưa xác minh trạng thái.
- Failover phải bảo toàn task progress trong giới hạn có thể xác minh.
- Không cam kết exactly-once execution đối với external side effects nếu không có cơ chế đảm bảo.

## 6. Unverified assumptions

- Scheduler algorithm chưa verify bằng compile/test.
- Persistence schema cho task queue chưa thiết kế chi tiết.

## 7. TASK-DOMAIN-001 implementation

### Ownership

- `TaskQueue` sở hữu task records, dependency graph và explicit queue positions.
- `SequentialScheduler` sở hữu `TaskQueue` và một `active_task` slot duy nhất.
- Không global mutable state, async runtime, worker, polling hoặc event bus.
- Task/dependency records không tự evict; attempt outcome history bounded theo capacity do caller cấu hình.

### Transition matrix

| From | Action | To |
| :--- | :--- | :--- |
| `BACKLOG` | dependencies completed | `READY` |
| `READY` | start | `RUNNING` |
| `RUNNING` | wait approval | `WAITING_APPROVAL` |
| `WAITING_APPROVAL` | explicit approval | `RUNNING` |
| `RUNNING` | wait quota | `WAITING_QUOTA` |
| `WAITING_QUOTA` | explicit recovery signal | `RUNNING` |
| `RUNNING` | pause | `PAUSED` |
| `PAUSED` | resume | `RUNNING` |
| active | verified completion | `COMPLETED` |
| active | verified failure | `FAILED` |
| inactive non-terminal | cancel | `CANCELLED` |
| active | cancellation requested | state giữ nguyên, reason `CancellationPending` |
| active + cancellation pending | cancellation confirmed | `CANCELLED` |
| active | outcome unknown | `PAUSED`, reason `OutcomeReconciliation` |
| reconciliation required | explicit reconciled completion/failure | `COMPLETED` / `FAILED` |
| `FAILED` | retry policy | `READY` hoặc `BACKLOG` |
| `CANCELLED` | explicit cancelled-retry policy | `READY` hoặc `BACKLOG` |

Mọi transition ngoài matrix trả typed error. Terminal task không tự quay lại `RUNNING`; retry tạo execution attempt mới khi được scheduler start lại.

### Dependency policy

- Reject self, duplicate, missing và circular dependency.
- Cycle detection dùng deterministic DFS trên `BTreeMap/BTreeSet`, không graph library.
- Task chỉ `READY` khi mọi direct dependency `COMPLETED`; điều này bảo toàn transitive dependency theo graph.
- `FAILED` và `CANCELLED` dependency trả structured blocked reason và không được coi là completed.
- Không có delete API nên dependency reference không bị mất.

### Scheduling policy

1. Task phải `READY` và dependency-eligible.
2. Priority cao hơn trước.
3. Explicit queue position nhỏ hơn trước.
4. `TaskId` làm stable deterministic tie-break.

`RUNNING`, `WAITING_APPROVAL`, `WAITING_QUOTA` và `PAUSED` đều giữ active slot. Chỉ terminal outcome đã xác minh mới release slot; không có safe suspension policy trong milestone này.

### Execution safety

- `ExecutionAttemptId` gồm task identity và checked monotonic sequence.
- Completion/failure/cancellation/reconciliation phải khớp active task và active attempt.
- Stale event từ attempt cũ bị reject.
- Pause/resume giữ nguyên attempt; retry tạo attempt mới.
- Cancellation request không đồng nghĩa external execution đã dừng.
- Unknown side effect giữ active slot và chỉ đi qua explicit reconciliation API.
- Không replay tool calls, terminal commands hoặc file modifications.

### Read model

Read projection cung cấp ID/title, priority, state, dependency counts, blocked reason, typed actions, queue position, waiting reason, active task và counts theo state. Không có UI widget, localization string hoặc progress percentage suy diễn.

### Verification state

- Static source review: hoàn thành.
- `cargo check -p orbit_tasks`: `DEFERRED_HOME`.
- `cargo test -p orbit_tasks`: `DEFERRED_HOME`.
