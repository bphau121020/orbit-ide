# Orbit IDE

**A local-first coding workspace for reviewing what an AI agent does, what it can spend, and what it can safely resume.**

[Tiếng Việt](README.vi.md) · [Build on Windows](CONTRIBUTING.md#build-on-windows) · [Core checks](https://github.com/bphau121020/orbit-ide/actions/workflows/core.yml) · [Report a bug](https://github.com/bphau121020/orbit-ide/issues/new/choose) · [Security](SECURITY.md)

Orbit pairs a native Rust editor with a command-line client. Both use the same agent runtime and SQLite journal. If a tool starts and the app closes before its result is recorded, Orbit treats the outcome as unknown. It requires reconciliation before retrying so a restart cannot silently repeat the operation.

> **Development preview · Windows x64.** Build from source. Native visual acceptance and live provider verification are still open. There is no supported release package yet.

## Try the core without an API key

Start with a concrete question. If the only available models are paid, have unknown pricing, or might incur overage charges, which one should the agent use?

With Git, PowerShell 7 and the [pinned Rust toolchain](native/rust-toolchain.toml) installed, run the following from a terminal with a native linker. On Windows, use an x64 Visual Studio developer shell.

```powershell
git clone https://github.com/bphau121020/orbit-ide.git
Set-Location orbit-ide
pwsh -NoProfile -File ./scripts/check-core.ps1
```

Look for `zero_cost_lock_blocks_paid_unknown_and_potential_overage ... ok`. The [test](native/crates/orbit_models/tests/model_tests.rs) checks that all three candidates are excluded, no model is selected, and the request waits for the user.

The [check script](scripts/check-core.ps1) runs formatting, Clippy and tests for policy, routing and task scheduling. Cargo may fetch dependencies on the first run. With a warm cache, append `-Offline`. This check does not build the desktop app or call a model provider.

## What you can explore

| Workflow | Current scope | Evidence |
| --- | --- | --- |
| Start a session | Ask, Plan, Agent and Queue modes, saved context references and session model preferences | [Agent panel](native/crates/agent_ui/src/agent_panel.rs) · [CLI](native/crates/orbit_cli/src/main.rs) |
| Review edits | Inspect file changes and hunks, accept, reject or undo changes, and handle unsaved buffer conflicts | [Native review](native/crates/agent_ui/src/agent_diff.rs) |
| Control model use | Zero Cost Lock filters cost risk. Credential storage, model discovery and permission to dispatch are separate steps | [Routing](native/crates/orbit_models/src/routing.rs) · [Provider tests](native/crates/orbit_agent/src/providers.rs) |
| Inspect local activity | Open the loopback Control Center with a single-use code. Inspect session and provider state | [Server](native/crates/orbit_agent/src/control_center.rs) · [Browser fixture](native/crates/orbit_agent/tests/control_center.cjs) |
| Resume safely | Enforce one owner per profile, track running actions and reconcile uncertain outcomes | [Store](native/crates/orbit_store/src/orbit_store.rs) · [Recovery tests](native/crates/orbit_agent/tests/recovery_tests.rs) |

Groq and OpenRouter adapters have deterministic tests. A listed model or a saved key alone cannot authorize inference. MCP execution is limited to the approved in-memory `IsolatedLocal` path. These application rules do not provide an operating-system sandbox.

## Where to start in the source

The [native workspace](native/) is based on [Zed v1.31.0](https://github.com/zed-industries/zed/tree/d62d34e7670e83f6972ce583a54530bab66e8d9e). Orbit is maintained independently. The editor and GPUI come from that foundation. Orbit adds its own [workspace shell](native/crates/workspace/src/orbit_shell.rs) and the following Rust crates.

| Crate | Responsibility |
| --- | --- |
| [orbit_core](native/crates/orbit_core/) | Application identity and local-first policy |
| [orbit_models](native/crates/orbit_models/) | Model registry, routing, quotas and usage |
| [orbit_tasks](native/crates/orbit_tasks/) | Sequential scheduling, cancellation and task state |
| [orbit_agent](native/crates/orbit_agent/) | Shared worker, permissions, dispatch, tool journal and recovery |
| [orbit_store](native/crates/orbit_store/) | SQLite persistence, schema migration and profile ownership |
| [orbit_cli](native/crates/orbit_cli/) | Interactive terminal client |

## Contribute

A useful first contribution is a reproducible case where a cancelled task, an uncertain tool result or a dirty editor buffer behaves unexpectedly. Use a disposable workspace and synthetic data. Include the expected state and the state you observed.

Read the [contribution guide](CONTRIBUTING.md) for build commands, a local CLI walkthrough and the checks for each kind of change. See the [changelog](docs/CHANGELOG.md) and [verification tracker](docs/architecture/VERIFICATION_DEBT.md) for project history and open checks. Report sensitive findings through the [security process](SECURITY.md).

## Licensing

Orbit code is licensed under [GPL-3.0-or-later](LICENSE). Separately licensed components retain their own terms, including [GPUI](native/crates/gpui/Cargo.toml) under [Apache-2.0](native/LICENSE-APACHE). Keep the original copyright notices, component licenses and third-party attributions. See also the [upstream licensing notes](native/README.md#licensing).
