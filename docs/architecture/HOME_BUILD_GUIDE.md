# HOME_BUILD_GUIDE — CORE-001

## M0 recovery integrity gate

Trước khi chạy full native verification, xác minh source foundation đã được Product Owner cung cấp và provenance khớp `UPSTREAM_BASELINE.md`. Không dùng minimal `orbit_agent` workspace làm substitute.

```cmd
git rev-parse --show-toplevel
git status --short --branch
git ls-files native
cargo metadata --format-version 1 --no-deps
```

Chỉ tiếp tục full workspace check khi có `native/Cargo.lock`, `native/rust-toolchain.toml`, `orbit_core`, `orbit_models`, `orbit_tasks` và upstream workspace members. Nếu thiếu, giữ trạng thái `BLOCKED_PENDING_SOURCE_RESTORATION`.

## Recovery domain verification

Sau khi foundation workspace đầy đủ tại máy cá nhân, mở `D:\projects\orbit_ide\native` và chạy:

```cmd
cargo check -p orbit_agent
cargo test -p orbit_agent
```

Ghi output thực tế cho `RECOVERY-DOMAIN-CHECK` và `RECOVERY-DOMAIN-TEST` trong `docs/architecture/BUILD_VERIFICATION_QUEUE.md`. Không coi source review là compile/test pass và không chạy các lệnh này trên máy công ty.

Hướng dẫn build và verify tại máy cá nhân (DEFERRED_HOME). Không chạy bất kỳ lệnh build nào trên máy công ty.

## 1. Audit phần cứng và hệ điều hành máy nhà

- Kiểm tra Windows version, architecture (x86_64).
- Kiểm tra CPU, RAM, GPU, driver.
- Kiểm tra dung lượng ổ cứng trống (khuyến nghị ≥ 50 GB).
- Không sử dụng thông tin phần cứng máy công ty làm baseline.

## 2. Cài đúng toolchain theo upstream requirements

1. Cài Visual Studio Build Tools (MSVC x64/x86, Windows SDK ≥ 10.0.20348).
2. Cài Rust toolchain `stable-x86_64-pc-windows-msvc` (channel 1.100.0 theo rust-toolchain.toml).
3. Đặt toolchain MSVC làm default host.
4. Bật `LongPathsEnabled = 1` trong registry (yêu cầu administrator).

## 3. Verify MSVC environment

```cmd
where cl.exe
where link.exe
where rc.exe
```

## 4. Verify pinned Rust toolchain

```cmd
rustc --version
cargo --version
rustup default stable-x86_64-pc-windows-msvc
```

## 5. Upstream baseline verification

Mở `d:\projects\orbit_ide\native` và chạy:

```cmd
cargo metadata --format-version 1
```

Kết quả mong đợi: JSON metadata không lỗi, có 256 members (255 upstream + orbit_core).

## 6. Cargo metadata và lockfile validation

```cmd
cargo check --workspace --all-targets
```

Kết quả mong đợi: không lỗi compile. Nếu Cargo.lock cần cập nhật, chạy `cargo generate-lockfile` và ghi lại thay đổi.

## 7. Cargo check orbit_core

```cmd
cargo check -p orbit_core
```

Kết quả mong đợi: không lỗi compile.

## 8. Cargo test orbit_core

```cmd
cargo test -p orbit_core
```

Kết quả mong đợi: tất cả test pass (app_name, zero_cost_lock, account_not_required, auto_update_disabled, upstream_revision, environment_is_personal_use).

## 9. Native application build

```cmd
cargo build --release -p zed
```

Kết quả mong đợi: binary `zed.exe` (hoặc orbit.exe sau khi rebrand) sinh ra.

## 10. Application data isolation verification

Xác nhận Orbit không ghi đè dữ liệu/settings/credentials của Zed:
- Settings directory khác với Zed (`%APPDATA%\Orbit` vs `%APPDATA%\Zed`).
- Data directory khác với Zed (`%LOCALAPPDATA%\Orbit` vs `%LOCALAPPDATA%\Zed`).
- Credential namespace khác với Zed.
- Database location khác với Zed (`%LOCALAPPDATA%\Orbit\db`).

## 10-A. First-launch data isolation check

Khi chạy binary lần đầu:
- Xác nhận thư mục `%APPDATA%\Orbit` được tạo.
- Xác nhận thư mục `%APPDATA%\Zed` KHÔNG bị ghi đè hoặc sửa đổi.
- Xác nhận log file tên là `Orbit.log` không phải `Zed.log`.

## 11. Outbound network policy verification

Xác nhận không có kết nối outbound không mong muốn tại launch lần đầu:
- Không yêu cầu account login.
- Không khởi tạo cloud services.
- Không gửi telemetry ra ngoài.
- Không gửi crash reports.
- Không kiểm tra auto update.
- Không kết nối hosted AI services.

## 12. First launch

Chạy binary native lần đầu, xác nhận cửa sổOrbit mở thành công mà không lỗi khởi tạo.

## 13. Editor/workspace smoke test

Mở một file code, xác nhận editor hiển thị, workspace có thể load/lưu.

## 14. Trạng thái verification

Tất cả verification trên có trạng thái `DEFERRED_HOME` cho đến khi chạy tại máy cá nhân.
