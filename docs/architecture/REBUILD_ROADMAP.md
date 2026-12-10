# REBUILD_ROADMAP — Orbit IDE

## Reconstruction sequence

| Task | Scope | Status |
| :--- | :--- | :--- |
| `REBUILD-001` | Pinned Zed native foundation, workspace reconstruction, `orbit_agent` preservation and targeted verification | `COMPLETE (PASS; APP BUILD NOT RUN)` |
| `REBUILD-002` | `orbit_core` + `orbit_models`: identity, policy, registry, routing, usage, quota and performance | `COMPLETE (PASS; PROVIDER/NATIVE RUNTIME NOT RUN)` |
| `REBUILD-003` | `orbit_tasks`: shared task identities, dependency graph, lifecycle and sequential scheduler | `COMPLETE (PASS; NATIVE RUNTIME NOT RUN)` |
| `REBUILD-004` | `orbit_agent` integration with shared identities, router and task/recovery safety | `COMPLETE (PASS; NATIVE RUNTIME NOT RUN)` |
| `M0-HOME` | Native application build, identity, data isolation, local-first enforcement and first launch | `NOT_STARTED` |
| `CORE-002` | Native Monolith shell after M0-HOME gate | `NOT_STARTED` |

## Rules

- Historical reports remain historical references; reconstructed source is not claimed identical to missing source.
- Each task must verify prerequisite source before implementation.
- `REBUILD-004` completed the shared identity, actual routing, bounded recovery budget and scheduler coordination boundary; durable persistence and dispatch-time gateway revalidation remain future boundaries.
- Full Zed build/runtime is not implied by REBUILD-001 targeted PASS.
- `REBUILD-002` verifies domain crates and recovery regression only; provider runtime, persistence, task engine and native application runtime remain outside the boundary.
- `REBUILD-003` verifies the task engine and all existing domain regressions; `REBUILD-004` now verifies agent/recovery integration through public APIs.
