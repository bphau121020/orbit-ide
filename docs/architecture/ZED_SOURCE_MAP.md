# ZED_SOURCE_MAP — ARCH-001

## 1. Nguồn upstream

| Hạng mục | Giá trị | Mức xác minh |
| :--- | :--- | :--- |
| Repository | `https://github.com/zed-industries/zed` | Verified from official documentation |
| Baseline nghiên cứu | Tag `v1.31.0` (stable mới nhất tại thời điểm khảo sát) | Verified locally (`git describe --tags`) |
| Commit SHA | `d62d34e7670e83f6972ce583a54530bab66e8d9e` | Verified locally (`git rev-parse HEAD`) |
| Cách lấy | `git clone --depth 1 --branch v1.31.0 --single-branch` (không full history, không fork) | Verified locally |
| Thư mục research | `d:\HAUBP\research\zed-v1.31.0` (ngoài project, không ghi đè Orbit) | Verified locally |
| Dung lượng source | 127 MB tổng; `crates/` 91 MB; `.git` 27 MB | Verified locally |
| Số crate trong workspace | 255 crate (`crates/*`) | Verified locally |
| Số file Rust | 1.986 file `.rs` trong `crates/` | Verified locally |
| Số dòng Rust | ~1.861.328 dòng | Verified locally |
| Số package trong `Cargo.lock` | 1.813 package | Verified locally |
| Rust requirement | `rust-toolchain.toml`: channel `1.100.0`, profile `minimal`, components `rustfmt, clippy, rust-analyzer, rust-src`, targets `wasm32-wasip2`, `wasm32-unknown-unknown`, `x86_64-unknown-linux-musl` | Verified from source |
| Windows support | Có crate `gpui_windows`, có asset release Windows chính thức (`Zed-x86_64.exe` trong v1.31.0) | Verified from source + official docs |
| Edition | workspace-wide (`edition.workspace = true`) | Verified from source |

## 2. License boundary

| Nhóm | Số crate | Ví dụ | Ý nghĩa với Orbit |
| :--- | :--- | :--- | :--- |
| `GPL-3.0-or-later` | 210 | `zed`, `editor`, `workspace`, `project`, `language`, `ui`, `theme`, `agent`, `collab`, `db`, `assets` | Dùng/tái sử dụng các crate này khiến sản phẩm phái sinh thuộc GPL-3.0. Với Orbit là IDE cá nhân, không phân phối → chấp nhận được, nhưng phải ghi thành quyết định. |
| `Apache-2.0` | 37 | toàn bộ `gpui*`, `refineable`, `collections`, `util`, `scheduler`, `sum_tree`, `watch`, `path`, `http_client*`, `oauth_callback_server`, `cloud_api_*`, `ztracing*`, `zlog` | Tầng UI framework (GPUI) là permissive, có thể tái sử dụng tự do trong workspace riêng. |
| Khác | — | `LICENSE-GPL`, `LICENSE-APACHE` ở root | Biên license cần chốt thành DEC trước khi viết dòng code native đầu tiên. |

Điểm kiểm chứng quan trọng: `gpui` phụ thuộc **0 crate GPL** (kiểm tra trực tiếp `crates/gpui/Cargo.toml`) → có thể tách GPUI sang workspace Apache-2.0 sạch.

## 3. Cấu trúc repository

| Thư mục | Nội dung |
| :--- | :--- |
| `crates/` | 255 crate của workspace (editor, gpui, agent, collab, ...) |
| `crates/zed/` | Binary chính `zed` (`src/main.rs`, `src/zed.rs`) + `visual_test_runner` |
| `crates/cli/` | CLI binary của Zed |
| `assets/` | `keymaps/` (gồm `default-windows.json`), `settings/` (`default.json`, `initial_user_settings.json`), themes, icons, fonts |
| `script/` | Build/bundle scripts (`bundle-windows.ps1`, `install-linux`, `licenses`, ...) |
| `ci/`, `compose.yml`, `corgi.toml` | CI, docker compose, proc-macro server config |

Ghi chú build profile (Verified from source, `Cargo.toml` root): có `[profile.dev]` với `split-debuginfo = "unpacked"`, `codegen-units = 16`, `debug = "limited"`, `incremental = true`; cùng nhiều override `opt-level = 3` cho proc-macro và `wasmtime`, `tree-sitter`, `resvg`, `taffy`. `.cargo/config.toml` bật `-C target-feature=+crt-static` trên Windows (ghi chú upstream: "fixes the linking issue when compiling livekit on Windows").
