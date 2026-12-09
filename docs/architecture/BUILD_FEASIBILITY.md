# BUILD_FEASIBILITY — ARCH-001

Xác minh khả năng build Zed v1.31.0 (và do đó Orbit theo phương án B) trên Windows thực tế. Không chạy full release build, không cargo clean, không tải toàn bộ dependency. Mọi kết luận có mức xác minh rõ.

## 1. Source revision & cấu trúc

| Hạng mục | Giá trị | Mức xác minh |
| :--- | :--- | :--- |
| Repository | github.com/zed-industries/zed | Verified from official documentation |
| Tag / SHA | v1.31.0 / d62d34e7670e83f6972ce583a54530bab66e8d9e | Verified locally |
| Thư mục | d:\HAUBP\research\zed-v1.31.0 | Verified locally |
| Crates / file .rs / dòng | 255 crate / 1.986 file / ~1.86M dòng | Verified locally |
| Cargo.lock packages | 1.813 package | Verified locally |
| Windows support | có crate gpui_windows, có release `Zed-x86_64.exe` chính thức | Verified from source + official docs |
| Toolchain pin | rust-toolchain.toml channel 1.100.0, profile minimal | Verified from source |

## 2. Build prerequisites (máy hiện tại)

| Yêu cầu | Giá trị máy | Phân loại | Mức xác minh |
| :--- | :--- | :--- | :--- |
| rustc / cargo / rustup | 1.100.1 | AVAILABLE | Verified locally |
| rustup default host | x86_64-pc-windows-gnu | INCOMPATIBLE (Zed cần MSVC) | Verified locally |
| Target MSVC đã cài | x86_64-pc-windows-msvc có sẵn | AVAILABLE (target ≠ host toolchain) | Verified locally |
| Visual Studio Build Tools / MSVC cl.exe | Không có | MISSING | Verified locally |
| Windows SDK ≥ 10.0.20348 | Không có | MISSING | Verified locally |
| rc.exe (resource compiler) | Không có | MISSING | Verified locally |
| CMake (bắt buộc bởi 1 dependency) | Không có | MISSING | Verified locally |
| LongPathsEnabled | 0 (tắt) | MISSING | Verified locally |
| GPU backend Windows | DirectX 11 qua gpui_windows | AVAILABLE | Verified from source |
| Vulkan runtime | Có (không dùng renderer hiện tại) | AVAILABLE | Verified locally |

## 3. Cargo manifest & toolchain compatibility

- Root `Cargo.toml` workspace hợp lệ (255 thành viên `crates/*`), edition.workspace = true.
- `[profile.dev]` có `split-debuginfo = "unpacked"`, `codegen-units = 16`, `debug = "limited"`, `incremental = true`; override `opt-level = 3` cho proc-macro, wasmtime, tree-sitter, resvg, taffy. (Verified from source)
- `.cargo/config.toml` bật `-C target-feature=+crt-static` trên Windows (fix livekit linking). (Verified from source)
- rust-toolchain.toml pin channel 1.100.0; máy đang 1.100.1 GNU → cần cài toolchain 1.100.0-x86_64-pc-windows-msvc hoặc relax pin. (Verified locally + from source)

## 4. Native dependency requirements (từ manifest, chưa build)

- `libwebrtc` / `livekit_client` / `livekit_api`: collab, có ghi chú linking Windows trong `.cargo/config.toml` → rủi ro build Windows nếu giữ collab (đề xuất DISABLE).
- `aws-lc-sys`, `tree-sitter`, `resvg`, `taffy`, `wasmtime`: native dependency, có thể cần build toolchain C/C++.
- `gpui_windows`: DirectX 11, DirectComposition, DirectWrite → đủ với iGPU Intel driver hiện có.

## 5. Estimated build disk requirements (Estimated)

- Source 127 MB. Full dependency + build artifacts có thể cần tens of GB (1.813 package, 1.86M lines). Không chạy build để xác minh con số chính xác.

## 6. Potential build blockers (Not tested — chưa build thực tế)

1. Thiếu Visual Studio Build Tools + Windows SDK + cl/link/rc → không link/MSVC compile trên Windows.
2. rustup default host GNU, Zed yêu cầu MSVC host toolchain.
3. LongPathsEnabled = 0 có thể gây lỗi path quá dài với dependency sâu.
4. CMake thiếu cho dependency native nhất định.
5. libwebrtc / livekit linking trên Windows nếu không DISABLE collab.

## 7. Kết luận feasibility

- **Verified from source / official documentation**: Zed v1.31.0 hỗ trợ Windows, có gpui_windows và release Windows chính thức; manifest hợp lệ; toolchain pin rõ ràng.
- **Verified locally**: Máy thiếu toàn bộ chuỗi native build toolchain (MSVC, Windows SDK, CMake, host toolchain MSVC, long path).
- **Estimated**: Dung lượng build artifacts, thời gian build, ảnh hưởng libwebrtc/aws-lc-sys.
- **Not tested**: Chưa chạy `cargo build`/`cargo check` nào → không tuyên bố Zed build thành công.

Build feasibility hiện **BLOCKED** ở mức toolchain hệ thống, không phải kiến trúc. Cần Product Owner xử lý cài Visual Studio Build Tools + Windows SDK + rustup host MSVC + bật long path trước khi kiểm thử build thực tế.
