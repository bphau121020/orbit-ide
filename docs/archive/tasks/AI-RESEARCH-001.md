# AI-RESEARCH-001 — Provider Capability Research & Domain Corrections

## Objective

Xác minh Agnes AI, ClinePass, Groq, OpenCode Go, OpenCode Zen và OpenRouter bằng tài liệu chính thức; sửa sai lệch provider targets, quota policy và routing modes trong `orbit_models`.

## Scope

- Tạo provider capability matrix có nguồn, ngày kiểm tra và evidence status.
- Sửa tối thiểu source/test `orbit_models` liên quan correction đã xác định.
- Đề xuất adapter strategy, không triển khai transport hoặc adapter.
- Giữ AI-DOMAIN-001 ở trạng thái `UNVERIFIED`.

## Restrictions

- Không gọi provider API hoặc dùng credentials thật.
- Không reverse-engineer private endpoint.
- Không thêm dependency hoặc Orbit crate.
- Không sửa Zed application source hoặc prototype.
- Không chạy Cargo/native application/browser automation.
- Không thêm comment source.
- Không commit, push hoặc deploy.

## Verification

- Research/static source review tại máy công ty.
- `cargo check -p orbit_models` và `cargo test -p orbit_models`: `DEFERRED_HOME`.

## Next

Dừng để Product Owner review.