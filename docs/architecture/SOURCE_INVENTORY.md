# SOURCE_INVENTORY — REBUILD-002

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
