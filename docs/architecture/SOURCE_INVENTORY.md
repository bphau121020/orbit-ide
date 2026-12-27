# SOURCE_INVENTORY — REBUILD-002

## ORBIT-PRE-RELEASE-001 — 2026-12-14

- Current source hashes: `native/crates/orbit_agent/src/skills_mcp.rs` `5192487d37305aaa858c9b35f87ead8dc68c16b30f91d9b82afc9651b4d35c4f`; `runtime.rs` `79c98972c070a14c378d0e2d45a7b46fd213645e4d42f568aeb7d21fb4c438bc`; `worker.rs` `5b427723f8879974de6cac6de51b8ab22b0fcda7d4e905bb30d40b3d160c4376`; `native/crates/orbit_cli/src/main.rs` `80612cb2f68e48a5bb816a3191ffdf19a86aed8fc7413cc2ee2dacf1357cfb3c`.
- `native/target/debug/orbit.exe` is a generated debug artifact, not source inventory: 483,894,784 bytes, SHA-256 `cd4086bbbd30ca76bdfbddef3db43b3a3e6889de4b46929f360bec897a67ff34`, PE `Zed Dev 1.31.0`. The disposable startup profile is under `native/target/pre-release-disposable-profile` and existing profiles were not touched.
- `native/Cargo.lock` remains SHA-256 `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`; no new dependency or release artifact was added by this task.

## SKILLS-MCP-001 + CLI-001 — 2026-12-14

- `native/crates/orbit_agent/src/skills_mcp.rs` adds the Orbit Skills/MCP registries over existing `agent_skills` and `context_server` protocol types. SHA-256 `e8d10608db906aae861928f89c4272a5677db1b8e69be15727f598f6297e80bf`.
- `native/crates/orbit_agent/src/context.rs` adds untrusted skill context payload/trust classification. SHA-256 `0e79c23869f872b53a53eac6707c3bc89c240667f480a78ac87cc7ac5b072a36`.
- `native/crates/orbit_agent/src/runtime.rs` exposes actual local skill snapshots through `RuntimeReadModel`; SHA-256 `c6359c0ef6a61ce2f3beb04b5425f611aec3e673fad8c5cd0c0e649911b7d853`. `native/crates/agent_ui/src/orbit_management.rs` consumes skill/MCP state; SHA-256 `b4e158435b1086abf35f9c4212367ad0ed2852c76d96a4e50c8f7fa38c670e76`.
- `native/crates/orbit_cli/src/main.rs` is the standalone shared-runtime CLI target; SHA-256 `3a7ad6b75e65057269c8d6f2974b009ada3f37c8dbe0433456a2bbd15e9f14e9`. `native/Cargo.lock` SHA-256 `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`.
- No upstream Zed MCP protocol was duplicated, no native GUI target was replaced, and no executable was launched except the standalone CLI help/version probes.

## RECOVERY + COMMAND + NATIVE REVIEW — 2026-12-13

- `orbit_store` now has schema v3 ownership generation and process-backed Windows mutex lease; `orbit_agent/runtime.rs` validates the active generation before worker commands and persists/restores typed checkpoint payload v1.
- `orbit_agent/tools.rs` retains the existing bounded no-shell process runner for explicit `ExecuteUserCommand`; autonomous `ExecuteTool` command requests remain unavailable. `agent_ui/orbit_management.rs` consumes durable runtime changes in a native Review page and explicitly reports unavailable diff capability.
- Current source hashes: `orbit_store/src/orbit_store.rs` `3c689034d691d1000fdb3c05b89b7055c67f7b78c7b67893e62fd4f2180d8aac`; `orbit_agent/src/runtime.rs` `99ff4b9489e6b3305f33e0858bf08556a08e5ddcf0c2b048c1fa17a464183d19`; `orbit_agent/src/tools.rs` `e772d0e968db3f79e05558f51bf6d9ed9657d7d69fda2d0f1ec53bd988709145`; `agent_ui/src/orbit_management.rs` `ea5205ff8e573fa09aa70598982f15e6705a88f75c9ffb08f5d34e0c92d99e84`.
- Verification is 145 consolidated Orbit tests, orbit_agent 37/37, orbit_store 7/7, GPUI bridge 1/1, Clippy/fmt/check/diff PASS; Cargo.lock remains SHA-256 `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.
- Remaining implementation gaps are native unified diff/review actions, OS-contained autonomous execution, diagnostics wiring and the pre-existing/bounded GPUI test hang; no fabricated native surface was added.

## STORE-002-FIX + REVIEW-002 — 2026-12-13

- `orbit_agent/src/gateway.rs` now owns the durable pre-dispatch authorizer and explicit dispatch-boundary transition; `runtime.rs` supplies the session/turn/task context and persists the existing review ledger through `orbit_store`.
- `orbit_store/src/orbit_store.rs` exposes one-savepoint authorization for request/network/reservation and a committed boundary marker. No new database engine, ORM, dependency or Windows configuration was added.
- Current source hashes: `orbit_store/src/orbit_store.rs` `e4af31c45f9f83ed8f65436418fff0ac46e9c845472ec013e7eafddb0fc84c7c`; `orbit_agent/src/gateway.rs` `c8dcabb389c65e252ea08f9537a5a13b14bfb47ed93f75d021970afa6e4aa86e`; `orbit_agent/src/runtime.rs` `b7ffd1e660363bfb8aca667d4df99e6a24e84d938b9027a73312da3232f16394`; `orbit_agent/src/worker.rs` `5d7e13434054a4f35fd20010331ece20f6f2920ff3d1bc8ae2bb1fad51eb694c`; `orbit_agent/src/orbit_agent.rs` `93d8bd6a175ea2034dfa573d73e1a437e19a26c72a8ddf59c5bb776472dc3021`; `orbit_agent/tests/gateway_tests.rs` `ba794f8fe7ed47ed760ffeafb7b4b889c6bb9712cef0e983bcd3843d4e00d17a`.
- Verification is 142 consolidated tests, gateway 12/12, store 5/5, runtime 35/35, GPUI bridge/protocol 1/1 each, Clippy/fmt/check/diff PASS; Cargo.lock unchanged at `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.
- Review UI/diff surface, typed checkpoint restore and stale-owner takeover remain unimplemented/deferred; no fabricated diff or visual acceptance is recorded.

## STORE-002 — 2026-12-13

- `native/crates/orbit_store/src/orbit_store.rs` SHA-256 `3d4283640f354e22cb96108c63bb050c90080f940840dda0a1543cfed61a07a0` contains additive schema migration v2 and durable record APIs for requests, network attempts, lifecycle, usage, checkpoints, changes, recovery and runtime ownership. No new database engine or dependency was introduced.
- `native/crates/orbit_agent/src/runtime.rs` SHA-256 `d42c37b70963d3ac61be760493c7874de21af4d105a02d317f2bf252e02ebbd0`; `worker.rs` SHA-256 `5d7e13434054a4f35fd20010331ece20f6f2920ff3d1bc8ae2bb1fad51eb694c`. Runtime persists/restores request and review state, lifecycle/usage/quota/checkpoint transitions and change dispositions; worker owns single-writer acquisition/release at worker boundaries.
- Current verification: 141 consolidated Orbit tests, store 5/5, runtime lib 35/35, GPUI bridge/protocol 1/1 each, Clippy/fmt/check/diff PASS. `native/Cargo.lock` remains `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.
- Remaining source debt is explicit: gateway durable prepare/commit ordering, full typed checkpoint restore, stale-owner recovery and the pre-existing full `agent_ui` hang. No release artifact or executable was created/launched.

## EDITOR-BRIDGE-001-FIX — 2026-12-13

- `native/crates/util/src/util.rs` SHA-256 `4b8ee7a45ddfeb8ae8445adde9a3c970480c619d298c5e4c9e3f306bd4fc75ba` now resolves the nested `native/` development workspace only when its Cargo/assets layout is present.
- `native/crates/agent_ui/src/agent_panel.rs` SHA-256 `710f256bcf9cb6576ed6f3133017f7664eae2eeb9e7e532d5cf968ebc180a0bf`; `native/crates/agent_ui/src/orbit_buffer_bridge.rs` SHA-256 `31e53f1e530cf1a12c8b86648f5a9fe6a41f80e0f488015d2a12bb6837c6054f`.
- The source change adds only the nested-root regression and GPUI integration coverage plus channel lifetime handling. `native/Cargo.lock` remains SHA-256 `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.

## EDITOR-BRIDGE-001 — 2026-12-13

- Added `native/crates/agent_ui/src/orbit_buffer_bridge.rs` (SHA-256 `5e226720aed77a51fd9ba173f8c9c13da43d600e740e144a1f03a292b54bdc2f`) and registered it in `agent_ui/src/agent_ui.rs`.
- Production bridge changes: `agent_panel.rs` SHA-256 `37e75ea96828f44112a797826c5eb354a5fde568840c6c0fdb45e4702cbe580b`; `agent_ui.rs` SHA-256 `fd67f58d8acc28dee76578204d3241849fff8933d0879db396710e38020143c0`.
- Runtime integration hashes: `orbit_agent/src/runtime.rs` `970be0688fe05ae8f141deb398368adee54580e37a3f925d4ecf3a1451f75986`; `orbit_agent/src/tools.rs` `5c112d1bfe6393b9a062d583f7c48d833a1f3d5cacc706d8a8015b555320b19a`; `orbit_agent/src/orbit_agent.rs` `e18bfc0d88e9689869273b3d14d38883f438a49c663c6354d671729b048f7e0b`; `orbit_agent/src/worker.rs` `7f543e6e5c0d51037c37740184b293d1362c1c7940d5ff8113afcccf1912659a`.
- `native/Cargo.lock` SHA-256 remains `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`; no new dependency or manifest change.

## CORE-CLOSURE-001 — 2026-12-13

- `native/crates/orbit_agent/src/runtime.rs` SHA-256: `970be0688fe05ae8f141deb398368adee54580e37a3f925d4ecf3a1451f75986`.
- `native/crates/orbit_agent/src/journal.rs` SHA-256: `ee6927cabfaf2cee85cf50811ed0ecee0e543a5d74ad6ba537d43e8b7e026e9a`.
- `native/crates/orbit_agent/src/review.rs` SHA-256: `ccf20446e2abae6e45f2d41d38473e1bf498499bd04d3a11bc89511a8d4501f9`.
- `native/crates/orbit_agent/src/tools.rs` SHA-256: `5c112d1bfe6393b9a062d583f7c48d833a1f3d5cacc706d8a8015b555320b19a`.
- `native/crates/orbit_store/src/orbit_store.rs` SHA-256: `0dfb173a37653e655f181da89ab4047df9471422f774e7d1c19bafd32acb3db3`; `native/Cargo.lock` SHA-256: `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.

## MONOLITH-NATIVE-002 — 2026-12-12

- Added `native/crates/agent_ui/src/orbit_management.rs` and registered it in `agent_ui/src/agent_ui.rs`; the module owns one shared management read model and native GPUI page navigation.
- `agent_panel.rs` now owns the management surface entity and `Manage` toggle inside the existing AgentPanel. It preserves the inherited workspace/editor/terminal shell and does not add a second application shell.
- The adapter accepts real `ModelRegistry` and `RoutingDecision` inputs, and exposes optional `ObservatorySnapshot`, `RequestLifecycle`, `QueueReadModel` and `PermissionAudit` data. Default state is unavailable/empty because the runtime event bridge is not yet the owner.
- Provider rows are derived only from `ProviderId::ALL`; no credentials, guessed endpoint, provider request or external MCP process was added. No new external dependency was introduced.

## MONOLITH-NATIVE-001 — 2026-12-12

- Native Agent Workspace integration changed `native/crates/agent_ui/src/agent_panel.rs` and registers `native/crates/agent_ui/src/orbit_workspace.rs`; `agent_ui/src/agent_ui.rs` exposes the module and `agent_ui/Cargo.toml` consumes the four existing Orbit crates.
- `native/Cargo.toml` now declares the existing `orbit_agent` workspace path; `native/Cargo.lock` records only the resulting internal dependency edges. No external dependency or upstream profile changed.
- The read model is truthful at the current boundary: local-first policy is actual state, while task queue, request lifecycle and recovery state remain `Option` until the runtime event bridge/store is implemented. No fake provider/session data is included.
- Verification lock SHA-256: `fedd261e29cbc1b8342ec310d73354bff45a3882940999cbce0e64fe5ea68b77`; generated target artifacts remain outside source inventory.

## CORE-002-NATIVE — 2026-12-12

- Changed native source: `native/crates/zed/src/zed.rs` only; system tab grouping now uses Orbit's lower-case application identity. No Cargo manifest or lockfile change.
- Native capability ownership remains reuse-first: Zed/GPUI owns editor/workspace/project/terminal/Git/LSP/settings behavior; Orbit owns identity, profile paths, local-first policy, Startup Safety and future read-model adapters.

## M0-HOME-003-SAFETY-CLOSURE — 2026-12-12

- Latest scoped source includes Windows restart-profile reuse, Context Server entry gate, agent registry refresh gate and Orbit-scoped development credentials.
- Verification source boundaries: `BlockedHttpClient`, `LocalFirstPolicy`, `paths::validate_custom_data_dir`, `profile_identifier`, Windows mutex/named-pipe callers, LSP automatic start gate, extension capability gate and Git remote gates were inspected.
- Filesystem probes: junction is an actual `ReparsePoint` and symlink creation is blocked by missing Administrator privilege; no existing Zed profile was touched. Synthetic IPC names are Orbit-only and profile-distinct.
- Integrity: `native/Cargo.lock` SHA-256 is `2cdd350c807a6e20cf813427bdd028e958adbf5d5c017aeb4a762fa8c44071d8`; no dependency version change. Generated probes remain under `native/target/`.

## M0-HOME-003-RESOURCE-FIX — 2026-12-12

- Workspace HEAD `b9f388c87271efb90e65f08478e83b0fb9bbaf36` có thay đổi chưa commit. Nền upstream vẫn là Zed v1.31.0. Rust 1.100.0 MSVC, bundle và release profile giữ nguyên.
- Cargo.lock trước sửa `33640acbf703f00810a1f4528764aaa8882393e2031caf761f8c0dd3ff53677e`, sau sửa `2cdd350c807a6e20cf813427bdd028e958adbf5d5c017aeb4a762fa8c44071d8`. Thêm 6 tham chiếu orbit_core (git, context_server, copilot, project, remote, node_runtime) và sha2 0.10.9 sẵn có cho paths. Không đổi phiên bản.
- Profile Windows mặc định dưới LocalAppData/Orbit/<kênh>. Với --user-data-dir, thư mục chỉ định là gốc chứa thư mục con theo kênh. paths, cli, windows_only_instance, util và zed_credentials_provider dùng định danh Orbit. Không di chuyển dữ liệu cũ.
- Các điểm chặn và giới hạn được ghi trong VERIFICATION_DEBT. Test mới ở orbit_core, paths và http_client/tests/orbit_offline.rs. zed/build.rs nhận diện layout build/<crate>/<hash>/out.
- Bản release cũ chỉ có zed.exe cạnh thư mục build. Hai tệp x64 trong release/build trùng nội dung gói cache Microsoft.Windows.Console.ConPTY.1.25.260710002-preview.nupkg theo SHA-256. Chưa xác minh độc lập chữ ký hoặc nguồn gốc gói, chưa xác minh đóng gói Orbit.

## M0-HOME-003 current safety reconciliation — 2026-12-12

| Area | Evidence | Result |
| :--- | :--- | :--- |
| Orbit identity | `orbit_core`, release metadata, `crates/zed/Cargo.toml` binary and bundle identifiers | PASS; package `zed` retained, binary `orbit.exe` |
| Local data isolation | `crates/paths/src/paths.rs` validation and regression tests | PASS; absolute/traversal/reparse/Zed collision checks |
| Credentials and outbound startup | `credential_namespace`, `BlockedHttpClient`, telemetry and startup policy gates | PASS for startup defaults; explicit runtime boundaries remain deferred |
| ConPTY | `crates/zed/build.rs` and official Microsoft package in target output | PASS for extraction/copy probe |
| Cargo.lock | SHA-256 `33640acbf703f00810a1f4528764aaa8882393e2031caf761f8c0dd3ff53677e` | PASS; only 7 internal dependency edges added |
| Release artifact | Exact pinned release command | BLOCKED by LLVM memory exhaustion; `orbit.exe` not produced |

The source changes are limited to the identity/safety scope and the host-specific ConPTY extraction failure. No dependency version, upstream profile, or existing verified baseline executable was overwritten.

## HOME-MODE-001 current reconciliation

The handoff source set was verified in the current workspace. `native/Cargo.lock` remains `e692c8a4c80bef549bb35bc8280843297b7e20389ea3756236f37c6f51fc0868`; the four Orbit manifests and all scoped modules/tests exist. Current workspace manifest hash is `9322eeb8dd778f4930b248170c3fa60f2d105d87f6d95ae80ffe7f548493e2db`. Rustfmt normalized the new Orbit source/tests before MSVC verification, so the following current hashes supersede the corresponding historical handoff values:

| File | Current SHA-256 |
| :--- | :--- |
| `orbit_agent/src/context.rs` | `35a18da626919bb3ea35dc4c5ec605086c4ad8b98f717e216437e5ac82642f9e` |
| `orbit_agent/src/domain.rs` | `5ae989ddbfdb7f38947be1096a2287983aeffb4d6cc84c3a4e1f82cffe353768` |
| `orbit_agent/src/gateway.rs` | `7711e2b11cbabd5ff6351df3f1b8bb79f14b9c46f97e59db90a358ec1a9f4998` |
| `orbit_agent/src/orbit_agent.rs` | `2869e6712e310df3bd62be400700ac360468b0f47103cde33e02ac4fb3d93c0c` |
| `orbit_agent/src/tool_permissions.rs` | `a039d9367c8319f04e9708d5b699d2446831b54f3099fbdd2875f49409f10b97` |
| `orbit_agent/tests/context_tests.rs` | `1b51f0d95076917674e80123e281e2198e04ec0dd2fe6e062cd0fa377813d2a2` |
| `orbit_agent/tests/gateway_tests.rs` | `0a4e56975f0388eb971568202ec21534e65c686b5a2d0dc3491f82a0b7cdebd6` |
| `orbit_agent/tests/tool_permissions_tests.rs` | `dd07c915cfae39ee806e75f3c7de3b05a50076539221f55ef8f52577a2d96274` |

Unchanged handoff hashes were rechecked for the other scoped files. The changes are limited to rustfmt normalization and the verified fixes recorded in `STATUS.md`; generated `native/target/` and `.tmp/` remain excluded from source inventory.

## M0-HOME-001 current environment additions

| Hạng mục | Giá trị |
| :--- | :--- |
| Current pinned revision | Zed v1.31.0, `d62d34e7670e83f6972ce583a54530bab66e8d9e` |
| Current native Cargo.lock SHA-256 | `e692c8a4c80bef549bb35bc8280843297b7e20389ea3756236f37c6f51fc0868` |
| Rust project pin | `1.100.0`, minimal; rustfmt/clippy/rust-analyzer/rust-src; three declared targets |
| MSVC Rust state | rustc/cargo/std present; project components/targets missing |
| VS/MSVC state | VS 17.14.45; MSVC 14.44.35207; x64 tools operational via DevCmd |
| Windows SDK | 10.0.26100.0; header/lib/resource probes PASS |
| CMake state | Not found; required by pinned Windows guide and dependency path |
| Spectre state | Not verified; required component set remains unresolved |
| Long paths | Registry `LongPathsEnabled=1`; no Git global change |
| Current M0 status | `BLOCKED_PENDING_SYSTEM_PREREQUISITES` |

The current filesystem and this section supersede stale historical notes about missing `orbit_tasks`; the current inventory contains all four Orbit domain crates. Historical sections below remain for provenance and are not current environment evidence.

## HOME-HANDOFF-001 — current filesystem handoff evidence — 2026-12-11

| Check | Evidence | Result |
| :--- | :--- | :--- |
| Native workspace | `native/Cargo.toml`, `native/Cargo.lock`, `native/rust-toolchain.toml` | Present; four Orbit members listed at `native/Cargo.toml:277-280` |
| Orbit crates | `orbit_core`, `orbit_models`, `orbit_tasks`, `orbit_agent` | Present in filesystem; manifests and source/tests inventory complete |
| New domain modules | `context.rs`, `gateway.rs`, `tool_permissions.rs`, `domain.rs`, plus existing checkpoint/journal/recovery | Present under `native/crates/orbit_agent/src/` |
| Regression tests | context, gateway, tool permissions, domain integration, recovery, model and task tests | Present; not executed in OFFICE_MODE |
| Specifications | runtime, persistence, native handoff, traceability, freeze and verification trackers | Present; hashes recorded below |
| Missing scoped files | Required Orbit crates/modules/tests/specifications | None observed by targeted inventory |
| Unexpected material | `native/target/`, `.tmp/` | Generated/local staging; excluded from handoff source set |
| Credentials/company data | Scoped Orbit source/tests contain no credential files or raw secrets; prototype credential field is empty/mock | No transfer authorized; credential isolation remains HOME_MODE concern |

### Current SHA-256 manifest

`native/Cargo.lock` = `E692C8A4C80BEF549BB35BC8280843297B7E20389EA3756236F37C6F51FC0868`.

Orbit manifests: `orbit_core/Cargo.toml` `CF149BB00DC2D1213D8FA24EB18E8DDC4EB3081A3DB23D4C4F2BEDBB1205E9C5`; `orbit_models/Cargo.toml` `EB81ACEB24F87FAC6B7D2B583B4ACC94EAAD2C23A156035134F10B6B6D7B45FF`; `orbit_tasks/Cargo.toml` `517B6E51DD6133EB2D53410EEDF07BF8C97564B4270CF08E041B157362728648`; `orbit_agent/Cargo.toml` `014A2582B1C6EA8D5EBDD8E081561D684C0DB92099ADFB98C914DFA6085D139E`.

Orbit source/test hashes are the current handoff manifest: `orbit_agent/src/{checkpoint,context,domain,failure,gateway,journal,orbit_agent,recovery,tool_permissions}.rs` = `86F30EB3868EB4B670D2B151DBFAC512C522229922180A68C9DF58180580F591`, `341E1B57A0613DAF894B965F6A00CE5D131B523EFB7BC99ABFE72DF9B2EA3974`, `9C7F90BA201853FF7435C55305E4DBB39B2F4CE0B67168877C3C03DE59EC79E5`, `E498D2B30321AA36A7852221F89FDC6E128E255B241FBE7D2C903FA3998FDC2E`, `3FA74C0ABAF959323EF1D156208832C4D157C3362F21A54C424D2D78D6BE8D00`, `C29766CC7B7CC57B655FD615CBE713813B8259A6BED5D3AB15FD8748102696DE`, `DBE06F0AC46A5BE7D2AFFB95D7376BB8B476A3DE036261AD4E8AC077A3043EA8`, `EC4C16A04F5BEFA103DCB44E7C61FE82EFDF573F0C044F6BDF854AE056E4DA9C`, `D9C25A68F55A7BBA12F64A35D52BD32D35B3C988E0CB2267523D36E36EC32AEE`.

Tests: `orbit_agent/tests/{context,domain_integration,gateway,recovery,tool_permissions}_tests.rs` = `F813189F06572D248FBD5CCAF15AA49592362E2BDE2CEB05430D484209A1FD63`, `DE6ABA62338FAB81F7C72BA3DA74B3239774EE3D65162DC3C5E9402CDC1C714D`, `FF6F45FAE6CE0D1DE52835D3642E3DFD667C16E0D6F80885CD416EE98A5F8E2D`, `FE1B87AC9467654E1D9FC12282151D762C6F5B9DB0F36463D4A30F1EEC3BDEFB`, `A147DDB7648A23A2075D84E0451BB13CE9DEA611E23E2F1CECCB8F0A58B2D3AA`.

`orbit_core/src/orbit_core.rs` `532A829824AA60F6F656E8EE4756DF079554A4A7AD7ED269ADECFC262AC5F6A2`; `orbit_models/src/{model,orbit_models,performance,quota,registry,routing,usage}.rs` = `079FDA4ADC3A3A777ADD03987A53553FB1F796554EDBEB6DB9AD7A77B5690077`, `9C02E5702D206F28898036E70CB7650782EF7AD63924B21EE6CAA0258DC5C083`, `23B0D929D76309A21427EA12C98A0C5AD472D6C89F46DEA6F07225FD0D1B82AC`, `FEA33A22F70008794A8103FE41A22DA8C7833C58EE1F924136E2A3DCD8E3C4D7`, `9C4AA9D43D0AC9C8270E31AEE0609EAAD695359FBEF4A833986E6B16A6BD54BC`, `61183CE2873F1454709F8456303E85DDCF638EFC769986BCC1C7F5497C1A7B90`, `F677E12CF355128B9AF135E1D66B81C8775BE67B01C4E66EE3860D1B76EF1589`.

`orbit_tasks/src/{orbit_tasks,queue,scheduler,task}.rs` = `8458D717C0274210A23F77252302D70319557B9070CD0E2606DCBD813455F55D`, `77ACF1040A39A72D2C99892D921BCE679984CD35FB32A630EFBE9F49643A9348`, `892FD639870E71AF8A4F9D3B3DD614AC3D94953802FAAF9D618A04530E9FC7C6`, `CF5844C2120952FE419008BC3EA92453365E3A23B2C4A769C0EC9E08B90320D2`.

Additional test hashes: `orbit_models/tests/{intelligence_tests,model_tests}.rs` = `9EC2329C497CB5476780108FFF16D791E32228F2DD10D72328C6C23EDC221743`, `999EA71F4250604FDD9CB7E5F133D2CD599928A04E181556EDACE74B0E747BB6`; `orbit_tasks/tests/task_tests.rs` = `DF35776F5010C1FA032C357955A89D46E9C7BDA24084C4222C7360D2B2DB2743`.

### Provenance and handoff boundary

The native tree is documented as a fresh official Zed v1.31.0 source at revision `d62d34e7670e83f6972ce583a54530bab66e8d9e` plus reconstructed Orbit crates; it is not claimed identical to a missing historical fork. The current filesystem supersedes the stale historical sentence that `orbit_tasks` was not created. No VCS operation was used, so a complete change classification against repository history is not established; owner reconciliation is required before HOME_MODE execution. Nothing is transferred, uploaded, archived or synchronized by this handoff.

## REBUILD-004 current additions

| Hạng mục | Giá trị |
| :--- | :--- |
| Integrated recovery coordinator | `native/crates/orbit_agent/src/domain.rs` |
| Cross-crate integration tests | `native/crates/orbit_agent/tests/domain_integration_tests.rs` — 28 scenarios |
| Shared owner identities | `orbit_tasks::TaskId`, `ExecutionAttemptId`, `SessionRef` reused by checkpoint/journal |
| Recovery dependencies | `orbit_agent -> orbit_core`, `orbit_models`, `orbit_tasks`; no cycle |
| Current native Cargo.lock SHA-256 | `e692c8a4c80bef549bb35bc8280843297b7e20389ea3756236f37c6f51fc0868` |
| Current domain verification | 71 behavioral tests pass; metadata/check/test/fmt/clippy PASS |

## REBUILD-002 additions

| Hạng mục | Giá trị |
| :--- | :--- |
| Reconstructed Orbit domain crates | `native/crates/orbit_core/`, `native/crates/orbit_models/` |
| Native workspace packages/members after addition | `267 packages/members` reported by metadata; default member remains `zed` |
| Current native Cargo.lock SHA-256 | `e10718b778ee35ccaef51ba98af20fe2444746fe61fa7ae6c855d3a30bf4899f` |
| REBUILD-002 toolchain | `1.100.0-x86_64-pc-windows-gnu` |
| Domain dependency policy | Standard library; `orbit_models` depends only on local `orbit_core` |

## REBUILD-003 additions

| Hạng mục | Giá trị |
| :--- | :--- |
| Reconstructed task crate | `native/crates/orbit_tasks/` |
| Current native Cargo.lock SHA-256 | `42193b2a537e7510e9af4a4421ec9f6037913a69db7688c1f313c481dbefe94a` |
| Workspace dependency policy | `orbit_tasks` has no Orbit/upstream/third-party dependency |
| Task verification | 14 behavior tests; existing 29 domain tests pass |

## Provenance

| Hạng mục | Giá trị |
| :--- | :--- |
| Official remote | `https://github.com/zed-industries/zed.git` |
| Tag | `v1.31.0` |
| Revision | `d62d34e7670e83f6972ce583a54530bab66e8d9e` |
| Upstream tracked files | 4,424 |
| Workspace packages/members from metadata before REBUILD-002 | 265 |
| Default member | `zed` |
| Upstream Cargo.lock SHA-256 | `2FC9E01E17EB5A88C720E889962DBF6FCA82EA21E371595BD2B55947463D9A1D` |
| Integrated native Cargo.lock SHA-256 before REBUILD-002 | `9136ADB3828FB88468175DE5624840E20A7A4F1DB94D94769059F13552D127C8` |
| Toolchain | `1.100.0-x86_64-pc-windows-gnu` |

## Required paths

| Path | Classification | Evidence |
| :--- | :--- | :--- |
| `native/Cargo.toml` | Tracked modified | Upstream workspace manifest plus `orbit_agent`, `orbit_core`, `orbit_models` và `orbit_tasks` members |
| `native/Cargo.lock` | Tracked modified | Upstream lock plus local Orbit domain/recovery package entries |
| `native/rust-toolchain.toml` | Visible source | Pinned upstream toolchain |
| `native/LICENSE-APACHE` | Visible source | Upstream license |
| `native/LICENSE-GPL` | Visible source | Upstream license |
| `native/crates/zed/` | Visible source | Upstream application crate |
| `native/crates/gpui/` | Visible source | Upstream UI foundation crate |
| `native/crates/editor/` | Visible source | Upstream editor crate |
| `native/crates/workspace/` | Visible source | Upstream workspace crate |
| `native/crates/paths/` | Visible source | Upstream paths crate, unchanged in REBUILD-001 |
| `native/crates/orbit_agent/` | Tracked modified | Recovery source, shared identities, domain coordinator and integration tests |
| `native/crates/orbit_core/` | Reconstructed source | Identity, local-first policy and Zero Cost Lock declaration |
| `native/crates/orbit_models/` | Reconstructed source | Registry, deterministic routing, usage/performance/quota intelligence and Observatory |
| `native/crates/orbit_tasks/` | Reconstructed source | Typed task lifecycle, dependencies, sequential scheduler, cancellation/reconciliation and queue read model |
| `native/target/` | Ignored generated artifact | Excluded by `native/.gitignore`; not part of reconstructed source |
| `.tmp/` | Ignored local material | Staging, clone, backup and minimal workspace archive |

## orbit_agent hashes after integration

| File | SHA-256 |
| :--- | :--- |
| `native/Cargo.toml` | `98AF9B48E1CBA3C476022E820706601B9E52118E71F0E3B8F0F74B0436948CC5` |
| `native/Cargo.lock` | `9136ADB3828FB88468175DE5624840E20A7A4F1DB94D94769059F13552D127C8` |
| `native/crates/orbit_agent/Cargo.toml` | `D1DCFBC2E82137DA4545AA7F3E493A12CF2DD767FD7273AA002659003BE423D3` |
| `native/crates/orbit_agent/src/checkpoint.rs` | `4EF412D61EA66F395C18A0D2D3C7E943F8203B31241A094B7786D261EEF0B2AB` |
| `native/crates/orbit_agent/src/failure.rs` | `E498D2B30321AA36A7852221F89FDC6E128E255B241FBE7D2C903FA3998FDC2E` |
| `native/crates/orbit_agent/src/journal.rs` | `C29766CC7B7CC57B655FD615CBE713813B8259A6BED5D3AB15FD8748102696DE` |
| `native/crates/orbit_agent/src/orbit_agent.rs` | `452FF32B2D017D2803358B39D4C50BA9EBD2E891961929C265456C239A8970C2` |
| `native/crates/orbit_agent/src/recovery.rs` | `822159B9523E1B0AF2BDFD324F1C01D5653EE2AC6CAF799E5152A22BAC3CBAE7` |
| `native/crates/orbit_agent/tests/recovery_tests.rs` | `8528C65B92D764EE9098A47BA15EF8DB2612AFB07A7B0E9D3A27AA75F4149E03` |

## Outer Git classification

- Preflight branch: `main`, HEAD `36ba8a2513d7c9a22c88e9c2a71742db0c88d57f`, clean before reconstruction.
- Visible untracked native paths after reconstruction: 4,416; these are upstream source paths not present in the historical outer commit.
- Visible native Rust files among those paths: 2,072.
- Visible native manifests among those paths: 272.
- Historical minimal files are retained in `.tmp/native-minimal-pre-rebuild-01/` and `.tmp/M0-RECOVERY-001-backup-01/`.
- Required source, manifests and lockfile are not ignored. Only build targets and local staging are ignored.

REBUILD-004 supersedes the historical note that `orbit_tasks` had not been created. The current native inventory contains all four Orbit domain crates and the integrated recovery boundary; provider adapters, persistence and native runtime remain outside this task.

## Integrity notes

The reconstructed source is a fresh official upstream checkout plus the documented `orbit_agent`, `orbit_core` and `orbit_models` integration. It is not claimed identical to the missing historical fork. `orbit_tasks` source has not been created. Historical reports are supplementary evidence only.
## UI-011 HOME-HANDOFF redesign refresh — 2026-12-11

The prototype visual redesign is personal Orbit source, not generated artifact, credential material or company-owned data. No native source, dependency, Cargo.lock, Git or network operation was used. Current UI source hashes after structural redesign:

| File | SHA-256 |
| :--- | :--- |
| `prototype/styles/tokens.css` | `1590A999C8D2566287E45F47E23CA15EE64D140E6FD6F350F270633DAA8488DB` |
| `prototype/styles/shell.css` | `71240BA088CC5638BE3C83C37F1DF64FB496DCD505241317AD62AD0A69141E19` |
| `prototype/styles/views.css` | `CB6EEB34EB3B28265EB15F8FF2BC09AE6E2FC2CD1E57534A2F11AF2BD3593DE2` |
| `prototype/styles/enhancements.css` | `6B55913ECF3D642336CF63006959A381154D03207948D184302B21B132EFDD1D` |
| `prototype/js/views-core.js` | `5D228C18BFC06050FBA842F8EA52FDD70E9BA1E431C95327CDCCB808A54FB5B1` |
| `prototype/js/state.js` | `A6E88E63615EBBA9614BE964811BB5EF162E7A235F9268978EBE57F340ECD1C9` |
| `prototype/tests/ui011_visual_system.js` | `B8A7DEE29A03E3E0101DC3BD8F930318775751856A28C47E4089591B0BAC43F3` |

Inventory limitation: no VCS comparison was performed; browser visual approval, native GPUI equivalence and HOME_MODE runtime evidence remain unresolved.

## UI-011-FIX-04 adaptive Agent panel refresh — 2026-12-11

| File | SHA-256 |
| :--- | :--- |
| `prototype/js/views-core.js` | `7D8174ABCA63597F471E4240962A6A22BB7A38658065535E6548DA7D786B96B4` |
| `prototype/js/state.js` | `E74B48E8D428C4C18E8FB2343791218FFF90F701ECB0A66B46E733B81FFA90A9` |
| `prototype/js/app.js` | `778E68BFEE75C3FD04323DF5470E474B1E8B1003BDABC339FCF490400FE585A2` |
| `prototype/js/enhancements.js` | `82C95A63FF13FF195877FA5CDE78C4CAD182E3D9049A40CEE022E6327A971BD5` |
| `prototype/js/shell.js` | `8B7E98E5CFD18102CA7E796B356941E928BE651C4E22111D1DC8B6410DF9F53C` |
| `prototype/styles/shell.css` | `66B3974BD0A834597B30D9C8B6A0FB41CFE61F28BCD1E1C5AD4EA042C804A841` |
| `prototype/styles/views.css` | `CC342CAB3141F92119D4F80F9812C226E18A7CFB6F643F0C8CBE5348AFBBBFC7` |
| `prototype/tests/ui011_fix04_adaptive_layout.js` | `2D07C40DA15B93A7BA29346A8AF5ACBF5C125FF2FBF10F05A3C45247F7480DA7` |

Browser evidence is limited to the authorized local Live Server; no VCS comparison, native modification or external transfer was performed.

## IDE-CORE-002-PREVIEW source refresh — 2026-12-11

| File | SHA-256 |
| :--- | :--- |
| `prototype/js/state.js` | `FB09F108A6A1BCE14689532E967B72EA9B917D4A10DBE2A6488733033FB05FCE` |
| `prototype/js/views-core.js` | `BAD635E67410174F6EDBA30748E5EEB1C8213F9A81E1239A9CA3E44EEB5C2E6A` |
| `prototype/js/app.js` | `301906289839E4725C3BE0F3199BB0C2EC054CC1258CD6139AF1A9DA282A2B31` |
| `prototype/js/shell.js` | `D20AC07C4849A366F16BDD6A0C0023BB97C68C70BEEB9BDE57B713498B620FB5` |
| `prototype/styles/shell.css` | `3213EF7AEB8F0949F8777B2CF63D765CA203A7F02469F4C56F466409E7258C4E` |
| `prototype/tests/ide_core_002_preview.js` | `2251361777087C282918BA2908B12A307F54794FC2CF2C14D2B40C99BC172F8E` |

No native Rust, Cargo, external network, real Git or workspace file mutation was performed.
## UI-011-FIX source refresh — 2026-12-11

| File | SHA-256 |
| :--- | :--- |
| `prototype/js/views-core.js` | `6BDC2991F2023F7723CA3C54C8315EB8601781BBE0CC82BA0CE49BAE3A818632` |
| `prototype/js/state.js` | `3F04F3B16D1B71C1F49DDB96FF4BA25307364DE5A5CF0B7EC58F5DACA837CC20` |
| `prototype/js/app.js` | `13673557EF659E51412A8F33E23C9A29BE8B3D7279105EFB3EFA330218B6B6A9` |
| `prototype/js/enhancements.js` | `4FAEB88BB68E0EAA2B9ACC6C276F29F001E58EBE9056D0D399B1347A1C8821A6` |
| `prototype/js/shell.js` | `0D42F891522F60F4CCB1FB5F23765FB88E700818CECF7C3FB540CB89E868C010` |
| `prototype/styles/shell.css` | `E92D5F852B9CB09857AC732838BE85BE374DB86882337919FFA7634B7A483993` |
| `prototype/styles/views.css` | `9CBACA37014EC8864D4A827EE7C6D910D3CDDE9843EED97F0B2FE289AEB789F4` |
| `prototype/styles/enhancements.css` | `FF45247C370E4AE2AB76EC3EE6CD06057362AD3ECC1E02EA63CDB27962F0F544` |
| `prototype/tests/ui011_fix02_orb_layout.js` | `B97C884373ED77ACCAE010462DC5531C90C2ABE26DEC23D67576ABABFC5913F1` |
| `prototype/tests/ui011_fix_regression.js` | `0B604B95D1E4F563AAB884B5218C803F7C57D38D0C601804C6A5B2358B6A7C40` |
| `prototype/tests/ui011_fix03_resize_regression.js` | `F064832A8E95BDAB6D1A774FA3C2007F811B06748C1B2556117F39555F6626C5` |

Browser verification used the existing local Live Server only; UI-011-FIX-02 Orb row/static-position and UI-011-FIX-03 pointer-resize changes are reflected in the hashes above. No VCS comparison, native modification or external transfer was performed.
## IDE-CORE-003-PREVIEW source refresh — 2026-12-11

| File | SHA-256 |
| :--- | :--- |
| `prototype/js/components.js` | `2210DD3334AFCC5CE60CAFF575FB99118910B91CA1C77855D5D10E8ECA36A43E` |
| `prototype/js/mock-data.js` | `65DAEF4F6B22614A3B66748B4C06B6306A38A5A55CC2ED69E4A673D9BC19FB3B` |
| `prototype/js/views-core.js` | `78A482EBE1A004B438472430C578F865EAC5B6A14A2F90520BFBCDC122601B90` |
| `prototype/js/state.js` | `531A50F35A566F88473BA6470A125E8A3588EFCF75189B0628A017137D7778BB` |
| `prototype/js/app.js` | `73B95EB641BEDAFBCA70E59BBB89E97BDE1C56434747F46AE208CEE05B6FD6F3` |
| `prototype/js/views-ops.js` | `C9EE6A203447485862E8D30D464674912806E62D8FAC080F2046BF3CCF2DBAF4` |
| `prototype/styles/tokens.css` | `AB38E759B5912EC3EB59C0C5BE4A241280009AB6640DFCD841F3D3B67C3E2015` |
| `prototype/styles/shell.css` | `7E8FE712892FC7109FC384D65D28C53FE8BC416B1325FCAE04C3A403633D1046` |
| `prototype/tests/ide_core_003_editor.js` | `9A8173D882BD7AD67BBC3855CD53E8AAA9E42C8481FA11F4DDC28DCAF2305E53` |
| `docs/design/DESIGN_TOKENS.json` | `9B8427A53B1C010814EB465112AD899B6C21F82B86A595F7366656D5D182F482` |

These are personal Orbit prototype/specification files. The screenshot saved by Playwright under `.playwright-mcp/` is a generated verification artifact; no credentials, Cargo.lock, native Rust source, company-owned data or external transfer was used. No VCS comparison was performed; source provenance and native equivalence remain limited to the local pinned checkout and static symbol evidence.
- IDE-CORE-003-PREVIEW-FIX-01 source refresh — local personal Orbit prototype; no Cargo/native/VCS operation:

| File | SHA-256 |
| :--- | :--- |
| `prototype/js/views-core.js` | `5E2A772ABA7165B6E2A2A8297ADC58B880711300DD2E2C979CDC38D652F378AC` |
| `prototype/js/app.js` | `4490C8F4D290A9ECED52F54263073B90F1284F7E8B15DAFC5C1072970B3BD1B8` |
| `prototype/styles/shell.css` | `DD420B5DCF286CC81140A149130B5303339E1FDE6F4751947519BF5FE9FF23BD` |
| `prototype/tests/ide_core_003_editor.js` | `2990B8A58A75102C451319A081633B5B1AABAD1D5BE87F99CB8EDD02BA3DA505` |
| `prototype/tests/ide_core_003_fix01_editor_rendering.js` | `F75724055B8DF83AAC51FE47D2210C72B812CA6AF34627B0E6E37873FDD9B1E8` |

Generated verification artifacts are limited to the two Rust editor screenshots under `.playwright-mcp/`; no credentials, Cargo.lock, native source, company-owned data or external transfer was used.
- IDE-CORE-003-PREVIEW-FIX-01 final source refresh after removing unreachable legacy editor renderer:

| File | SHA-256 |
| :--- | :--- |
| `prototype/js/views-core.js` | `0C1DD40DF4870941A5E3105059B6A9173E36D8A14019CE2CB9BF18FE2DC846F1` |
| `prototype/js/app.js` | `4490C8F4D290A9ECED52F54263073B90F1284F7E8B15DAFC5C1072970B3BD1B8` |
| `prototype/styles/shell.css` | `DD420B5DCF286CC81140A149130B5303339E1FDE6F4751947519BF5FE9FF23BD` |
| `prototype/tests/ide_core_003_editor.js` | `8ADA2C364AF720507F4DBC1AA660D166CA55137822A02B1BE58D9878F4962790` |
| `prototype/tests/ide_core_003_fix01_editor_rendering.js` | `F75724055B8DF83AAC51FE47D2210C72B812CA6AF34627B0E6E37873FDD9B1E8` |
## AGENT-RUNTIME-001 — 2026-12-13

- `native/crates/orbit_agent/src/runtime.rs`: session driver, typed commands/results/events, mode gates, routing/gateway lifecycle, permission boundary và bounded read model.
- `native/crates/orbit_agent/src/domain.rs`: public registry/task read-model và pause/resume adapters cho runtime.
- `native/crates/orbit_agent/src/context.rs`: context removal boundary.
- `native/crates/agent_ui/src/agent_panel.rs`, `orbit_management.rs`: GPUI consumer wiring từ `RuntimeReadModel`.
- Không có provider thật, executor thật, durable store hay launch path được thêm trong task này.

## AGENT-RUNTIME-002 — 2026-12-13

- `native/crates/orbit_agent/src/worker.rs`: authoritative worker, bounded command/event transport, GPUI/CLI clients, shutdown snapshot và deterministic worker tests.
- `native/crates/orbit_agent/src/runtime.rs`: typed registration commands cho model/provider/permission để worker giữ toàn bộ mutable runtime state.
- `native/crates/agent_ui/src/agent_panel.rs`: worker-backed GPUI ownership and command/inspection adapter.
- Không thêm dependency; provider/tool execution thực vẫn không được đăng ký trong production default.

## GATEWAY-001 — 2026-12-13

- `native/crates/orbit_agent/src/providers.rs`: Groq/OpenRouter adapters, approved HTTPS destinations, process-local credential boundary, bounded OpenAI-compatible SSE decoding, usage mapping, cancellation state và test fixtures.
- `native/crates/orbit_agent/src/gateway.rs`: `ProviderRequest.zero_cost_lock`, provider event sink và bounded provider-event handoff; existing routing/quota/reconciliation contracts remain authoritative.
- `native/crates/orbit_agent/src/runtime.rs`, `worker.rs`, `orbit_agent.rs`: provider signal delivery through the existing worker and normalized `AcceptStreamEvent` path.
- `native/crates/orbit_agent/Cargo.toml`: references only existing workspace crates `anyhow`, `futures`, `http_client`, `open_ai`, `serde_json`; no new external dependency.
- Live credentials, durable credential storage, provider discovery and real network calls are intentionally absent; no Zed credential migration or application launch.

## STORE-001 — 2026-12-13

- `native/crates/orbit_store/Cargo.toml` (`b15b7e2f955b8f0290ac8c4888ff6db70f7094021f2ae83023de918de6d3a684`) and `src/orbit_store.rs` (`067bf9fd32ebd8892852332b49909d3f96c956c30429de208d5fe8e63376ba61`) are the new durable Orbit store crate; it reuses workspace `sqlez`, adds no external dependency and never reads Zed credentials.
- `native/crates/orbit_agent/src/runtime.rs` (`631ee6a707cd374a1482a2029934c3fc32d99317dd38c08cb0af236095097140`) and `src/worker.rs` (`e18ea8da6f40c363886262b2e042246053bbc92ec22ef66ade9aecda4ce1b5ea`) add optional store ownership, restart restore and worker constructor wiring.
- Current manifest hashes: `native/Cargo.toml` `a4ec6da188be2055a5703dabafb7863af763ec8cd754cf286b2cd2a1caabcaa9`, `orbit_agent/Cargo.toml` `491e7d98cb6f107729bc907c43c413d67ad4b631c9820d9023f6304b91eadb28`; `native/Cargo.lock` SHA-256 `87190c167bae0d97e88ca929bed7859d265f39f2f91e787a85c7d929a49cab79`.
- Store verification is targeted and source-backed; crash interruption, full cross-process ownership, complete quota/journal/checkpoint restoration and native release/runtime remain unverified.

## TOOL-RUNTIME-001 — 2026-12-13

- `native/crates/orbit_agent/src/tools.rs` (`31cde24ef7f3b69823d5c642a9d8a13eafc43109a131b3e3bba8a5ecd250dcbf`) contains the bounded workspace/file/Git registry, typed outcomes and disabled unsandboxed Agent command boundary.
- `native/crates/orbit_agent/src/review.rs` (`0237ab38eaf08513dd16c80fe0dda10852ed5a41ad4a1d7bc186069c9e5928ed`) contains bounded change records, origin/disposition and revision-aware review ledger.
- `native/crates/orbit_agent/src/runtime.rs` (`2741e11cf5ce22bfac5a8ed7d71563b6c51499464c047a10ddaf714e6c703010`) adds task-turn attribution, durable-intent outcome-unknown handling and review/undo integration; `src/orbit_agent.rs` is `b2a153ad7400fbed679116f7f7322a866b489f73e37b1a7554e23e74fc731b61`.
- Manifest hashes: `native/crates/orbit_agent/Cargo.toml` `85e76730e54e3f4e3ec554d83c5d02cb2dc8d742d95e828181dd45d428e57797`, `native/Cargo.toml` `a4ec6da188be2055a5703dabafb7863af763ec8cd754cf286b2cd2a1caabcaa9`, `native/Cargo.lock` `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.

## ORBIT-MASTER-REVIEW-001 — 2026-12-13

- No new dependency or Cargo manifest change in this review fix pass; existing workspace `sha2`/`smol` edges remain, and Cargo.lock hash is unchanged.
- Existing Orbit source remains mixed tracked/untracked from the prior reconstruction; no unrelated files were reset, deleted or overwritten.

## CONTINUOUS PRODUCT DEVELOPMENT HANDOFF — FINAL SOURCE CHECKPOINT — 2026-12-19

- `native/crates/agent_ui/src/agent_diff.rs` contains the scoped T03/T06 deterministic fixture event path and reloads the open project buffer only after successful review outcomes; conflict/failed outcomes remain fail-closed.
- `native/crates/agent_ui/src/orbit_management.rs` contains stable Review-page and changed-file debug selectors; the final Clippy cleanup removes only redundant `String::into()` conversions.
- `native/crates/orbit_agent/src/runtime.rs` remains part of the prior uncommitted Orbit runtime work; no new dependency or manifest change was introduced in the final verification pass.
- `native/Cargo.lock` is unchanged, SHA-256 `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`; generated `native/target/.rustc_info.json` was restored after verification.

## ORBIT-FINAL-SPRINT — M02 SOURCE CHECKPOINT — 2026-12-19

- `native/crates/agent_ui/src/agent_panel.rs` now owns the scoped `OrbitConversationView` native surface, reusing `MessageEditor`, `GpuiRuntimeClient`, existing mode controls and the existing event subscription.
- `native/crates/orbit_agent/src/runtime.rs` and `orbit_agent.rs` expose durable `AgentTurnReadModel` prompt/response entries through `AgentSessionReadModel`; no persistence engine or event bus was added.
- `native/target/.rustc_info.json` is generated metadata and was restored after Cargo verification; no generated target file belongs to this checkpoint.

## ORBIT-FINAL-SPRINT — T09 SOURCE CHECKPOINT — 2026-12-19

- `native/crates/agent_ui/src/agent_diff.rs` now enforces a production dirty-`MultiBuffer` fail-closed guard before review runtime dispatch and tests the real Reject Button path with an unsaved RHS edit.
- No new dependency, manifest or lockfile change; the previous `NativeBufferBridge` scheduler experiment remains reverted.
# ORBIT-PRE-RELEASE-002 - 2026-12-16

- Scoped source hashes: `native/crates/orbit_agent/src/worker.rs` `5a7f1d16863e9b74ac2a7e7afbde2f3f4ebd55e78f51ba7e563de2cddfc781b7`; `native/crates/orbit_cli/src/main.rs` `1b967174b3deef4ed9fa51d4634c11256aa9b55106d15d90c545cc351febcdf8`; `native/crates/agent_ui/src/agent_panel.rs` `71bb442a09508d228d4ca46ba2362e8bc6c0e528761d14a353f49fdaf1c67b9c`.
- `native/Cargo.lock` remains SHA-256 `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`.
- No manifest, dependency, release artifact or upstream source change was introduced. Generated `native/target/.rustc_info.json` was restored after verification and is not part of the checkpoint.

# ORBIT-PRE-RELEASE-003 - 2026-12-16

# ORBIT-CORE-ACCEPTANCE-001 - 2026-12-16

# NATIVE-REVIEW-CLOSURE-001 - 2026-12-16

## NATIVE-REVIEW-CLOSURE-001 RESUME - 2026-12-17

- `native/crates/agent_ui/src/agent_diff.rs` now contains a test-only disposable Agent mutation fixture that drives `AgentRuntimeWorker`, `ToolRegistry`, `OrbitDiffPane` and durable review state without network, credentials or existing profiles.
- `native/crates/ui/src/components/button/button.rs` exposes the existing GPUI debug-selector capability for labeled Buttons; it is used only by the Orbit review controls' deterministic test selectors.
- No manifest or lockfile change; `native/Cargo.lock` SHA-256 is `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`.

- `native/crates/agent_ui/src/agent_diff.rs` adds `OrbitDiffPane`, reusing pinned `BufferDiff`, `MultiBuffer`, `SplittableEditor`, `GoToHunk` and `GoToPreviousHunk`; no second diff engine or Git working-tree substitution.
- `native/crates/agent_ui/src/orbit_management.rs` exposes the native diff entry point and explicit missing-evidence state. `agent_panel.rs` configures `AgentRuntimeWorker` with `paths::database_dir()/orbit.sqlite`; `orbit_agent/src/worker.rs` adds the store-path constructor.
- Final artifact hash: `native/target/debug/orbit.exe` `86e39a893a38e056960c21170c2c253f9a5cd1f07d952bd49bd1a8f5a67ce585`; Cargo.lock remains `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`.

- `native/crates/orbit_agent/src/tools.rs` now contains `DiagnosticRecord`; `orbit_agent.rs` re-exports it. `native/crates/agent_ui/src/diagnostics.rs` collects typed records from native `BufferSnapshot` diagnostics, and `agent_panel.rs` returns them through `InspectDiagnostics`.
- No new dependency or manifest change. `native/Cargo.lock` remains SHA-256 `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`.
- Existing Orbit runtime, worker, CLI, Windows metadata and documentation changes remain uncommitted by instruction; no unrelated source or generated target file is part of this checkpoint.

- Source hashes: `native/crates/agent_ui/src/agent_panel.rs` `df704a555672fec8712843dff5cc0e18615504847b526150e7e74e4facd9169b`; `native/crates/orbit_agent/src/worker.rs` `5a7f1d16863e9b74ac2a7e7afbde2f3f4ebd55e78f51ba7e563de2cddfc781b7`; `native/crates/orbit_cli/src/main.rs` `c55e63c7bbbf6dbf4a77ebb203449e77acc1f73a2f32bc7863edd39d4e52251d`; `native/crates/windows_resources/src/windows_resources.rs` `7442f3ae299909676fb984d8746e9ff4741ad7465a85d839f4a3bd5a8022c01d`.
- Final debug artifact: `native/target/debug/orbit.exe`, 483,960,320 bytes, SHA-256 `52c1891b0833092ad726d018b8dd54155b969633a7cd6ac7452556eb7a5a84c7`, PE `Orbit Dev`.

## NATIVE-REVIEW-CLOSURE-001 FINAL ACCEPTANCE — 2026-12-18

- Changed source: `native/crates/agent_ui/src/agent_diff.rs` now drives the existing review Button controls through mouse-move plus click in the deterministic GPUI fixture and verifies disk/restart/conflict outcomes; no new mutation fixture or review backend was introduced.
- Changed source: `native/crates/orbit_agent/src/runtime.rs::undo_change` persists the `Rejected` disposition after a successful rollback, closing the restart persistence defect found by the event-driven fixture.
- Native artifact: `native/target/debug/orbit.exe`, 484,429,312 bytes, SHA-256 `14d13cc45f8e4e1c1ec586602206be4f359618ad778d85c6fa5b77be663140ba`, PE Amd64/LargeAddressAware/WindowsCui, file/product version `1.31.0`.
- `native/Cargo.lock` remains SHA-256 `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`; no manifest/dependency change. Remaining T09/native executable Review evidence is verification debt, not missing production dirty-buffer guard.
- Cargo.lock remains `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`; comparison with historical `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb` shows the authorized internal Orbit workspace package/dependency edges (`orbit_agent`, `orbit_core`, `orbit_models`, `orbit_store`, `orbit_tasks`, `orbit_cli`) and no external version/checksum change.

## ORBIT-FINAL-SPRINT — BUILD CONTEXT CHECKPOINT — 2026-12-19

- Native source remains buildable with the existing pinned configuration when invoked from `native/`: debug `zed --bin orbit` passed offline/locked with Rust 1.100.0 MSVC and `-j 1`.
- The prior linker mismatch was an invocation-context issue (`native/.cargo/config.toml` omitted from a root-directory command), not a source or dependency modification. No source inventory item, manifest, lockfile or build policy was changed to address it.

- Final sprint changes cover orbit_agent, orbit_store, orbit_cli and agent_ui. Cargo.lock adds only existing paths and release_channel workspace edges for CLI Windows profile parity. The disposable provider transport is debug-only.

