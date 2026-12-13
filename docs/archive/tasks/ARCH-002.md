# ARCH-002 — Orbit Architecture & Technical Specification

## Objective
Thiết kế kiến trúc kỹ thuật cho Orbit IDE dựa trên quyết định Product Owner: Option A — Fork Zed + Orbit crates, Rust + GPUI, Windows desktop, single-user, local-first, personal use only.

## Approved Decisions
- Architecture: Option A — Fork Zed + Orbit crates
- Language: Rust
- Native UI: GPUI
- Design Freeze: APPROVED v1.3.0 (Monolith Fluid Experience)
- Development workflow: SOURCE_FIRST_BUILD_LATER
- Usage policy: PERSONAL_USE_ONLY
- Distribution: NONE
- Target: Windows desktop, single-user, local-first

## Deliverables
- `docs/tasks/ARCH-002.md`
- `docs/architecture/SYSTEM_ARCHITECTURE.md`
- `docs/architecture/CRATE_ARCHITECTURE.md`
- `docs/architecture/UPSTREAM_STRATEGY.md`
- `docs/architecture/AI_GATEWAY_SPEC.md`
- `docs/architecture/MODEL_ROUTING_SPEC.md`
- `docs/architecture/AGENT_RUNTIME_SPEC.md`
- `docs/architecture/TASK_QUEUE_SPEC.md`
- `docs/architecture/PERSISTENCE_SECURITY.md`
- `docs/architecture/NATIVE_UI_SPEC.md`
- `docs/architecture/PERFORMANCE_STRATEGY.md`
- `docs/architecture/IMPLEMENTATION_ROADMAP.md`
- `docs/architecture/BUILD_VERIFICATION_QUEUE.md`
- `docs/reports/ARCH-002.md`

## Updates
- `AGENTS.md`, `docs/DEVELOPMENT_WORKFLOW.md`, `docs/STATUS.md`, `docs/DECISIONS.md`
- `docs/architecture/VERIFICATION_DEBT.md`, `docs/design/FEATURE_TRACEABILITY.md`

## Restrictions
- Không triển khai production source.
- Không copy/fork upstream source trong task này.
- Không sửa source Zed.
- Không sửa prototype.
- Không cài dependency.
- Không cargo build/check/test.
- Không gọi AI API.
- Không screenshot.
- Không image generation.
- Không full repository dump.
- Không commit, push hoặc deploy.
- Không tự ý thêm comment source code.
- Không bắt đầu CORE-001.

## Next Task
CORE-001 — Orbit Fork Foundation.
