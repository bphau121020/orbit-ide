# AI-DOMAIN-001 — Model Registry & Smart Routing Foundation

## Objective
Triển khai Rust domain logic độc lập cho model registry, capability filtering, cost policy, quota state và smart model routing. Không phụ thuộc GPUI hoặc Zed agent runtime.

## Crate
- `native/crates/orbit_models/` — model registry, quota, routing
- `native/Cargo.toml` — đăng ký orbit_models vào workspace

## Restrictions
- Không sửa upstream Zed application source.
- Không sửa CORE-001-FIX implementation.
- Không sửa prototype.
- Không tạo thêm Orbit crate ngoài orbit_models.
- Không triển khai HTTP adapters, AI Gateway transport, agent, task queue.
- Không tích hợp GPUI.
- Không gọi API.
- Không cài dependency.
- Không cargo build/check/test.
- Không screenshot.
- Không tự ý thêm comment source code.
- Không commit, push hoặc deploy.
- Không bắt đầu task tiếp theo.

## Home verification
`cargo check -p orbit_models` và `cargo test -p orbit_models` tại máy cá nhân (DEFERRED_HOME).

## Next Task
Dừng lại để review.
