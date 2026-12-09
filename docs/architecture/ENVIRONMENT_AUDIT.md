# ENVIRONMENT_AUDIT — ARCH-001

Mức xác minh: `Verified locally` = đo trực tiếp bằng CLI trên máy hiện tại. `Verified from official documentation` = đối chiếu tài liệu build Windows chính thức của Zed. Không cài đặt hoặc thay đổi cấu hình hệ thống trong quá trình audit.

## 1. Phần cứng & hệ điều hành

| Hạng mục | Giá trị thực tế | Phân loại | Mức xác minh |
| :--- | :--- | :--- | :--- |
| OS | Microsoft Windows 11 Pro, build `26300` (`10.0.26300.10075`), 64-bit | AVAILABLE | Verified locally |
| Máy | Dell Tower ECT1250 | AVAILABLE | Verified locally |
| CPU | Intel Core Ultra 7 265, 20 core / 20 logical, base 2.4 GHz | AVAILABLE | Verified locally |
| RAM | 16 GB (17,179,869,184 bytes vật lý, ~15.46 GiB khả dụng) | AVAILABLE | Verified locally |
| GPU | Intel(R) Graphics (iGPU), deviceID `0x7D67`, driver `32.0.101.8991` (2026-08-24) | AVAILABLE | Verified locally |
| GPU backend (Windows) | DirectX 11 + DirectComposition + DirectWrite (`crates/gpui_windows/src/directx_renderer.rs`) | AVAILABLE | Verified from source |
| Vulkan runtime | Loader `1.4.350`, device api `1.4.356`, Intel proprietary driver, conformance `1.4.0.0` | AVAILABLE (không dùng cho renderer hiện tại) | Verified locally (`vulkaninfo --summary`) |
| Display | 1920 x 1080 | AVAILABLE | Verified locally |
| Disk C: | 464 GB tổng, 279 GB trống | AVAILABLE | Verified locally |
| Disk D: | 489 GB tổng, 439 GB trống | AVAILABLE | Verified locally |
| Long path support (registry) | `LongPathsEnabled = 0` | MISSING | Verified locally + Verified from official documentation |

Ghi chú GPU: tài liệu `zed.dev/docs/development/windows` nêu Zed dùng **Vulkan** trên Windows, nhưng source `v1.31.0` render bằng **DirectX 11** (`DirectXRenderer`, `D3D11CreateDevice`, `DirectComposition`). Đây là điểm lệch giữa documentation và source; kết luận kỹ thuật lấy theo source. Vulkan runtime vẫn có sẵn nên không phải rủi ro ở cả hai cách hiểu.

## 2. Rust toolchain

| Hạng mục | Giá trị thực tế | Phân loại | Mức xác minh |
| :--- | :--- | :--- | :--- |
| rustc | `1.100.1 (20ddd0171 2026-11-25)` | AVAILABLE | Verified locally |
| cargo | `1.100.1 (3acc79c0c 2026-11-05)` | AVAILABLE | Verified locally |
| rustup | `1.29.3 (edbc831ce 2026-11-02)` | AVAILABLE | Verified locally |
| rustup default host | `x86_64-pc-windows-gnu` | INCOMPATIBLE | Verified locally |
| Target đã cài | `x86_64-pc-windows-gnu`, `x86_64-pc-windows-msvc`, `wasm32-unknown-unknown`, `wasm32-wasip2`, `x86_64-unknown-linux-musl` | AVAILABLE | Verified locally |
| Toolchain Zed pin | `channel = "1.100.0"`, profile minimal, components rustfmt/clippy/rust-analyzer/rust-src | MISSING (máy có 1.100.1) | Verified from source (`rust-toolchain.toml`) |

Ghi chú quan trọng: Zed chỉ hỗ trợ toolchain **MSVC** trên Windows. Default host hiện tại là **GNU** nên chưa thể build Zed dù có target MSVC (target ≠ host toolchain). Cần `rustup toolchain install stable-x86_64-pc-windows-msvc` và đặt làm default cho build về sau.

Side effect cần ghi nhận: khi chạy `rustup target list` trong thư mục source có `rust-toolchain.toml`, rustup đã tự động tải toolchain `1.100.0-x86_64-pc-windows-gnu` cùng các target/component khai báo trong file. Đây là tác động ngoài ý muốn (không phải system dependency, không đổi PATH, không ảnh hưởng project). Có thể gỡ bằng `rustup toolchain uninstall 1.100.0` nếu Product Owner muốn.

## 3. Visual Studio / Windows SDK / build tools

| Hạng mục | Giá trị thực tế | Phân loại | Mức xác minh |
| :--- | :--- | :--- | :--- |
| Visual Studio / Build Tools | Không có: `vswhere.exe` không tồn tại, không có `C:\Program Files\Microsoft Visual Studio`, không có `C:\Program Files (x86)\Microsoft Visual Studio`, registry `VS7` rỗng | MISSING | Verified locally |
| MSVC compiler `cl.exe` | Không có trong PATH | MISSING | Verified locally |
| MSVC linker `link.exe` | Chỉ có `C:\Program Files\Git\usr\bin\link.exe` (GNU link của Git) | MISSING | Verified locally |
| `rc.exe` (Windows SDK resource compiler) | Không có | MISSING | Verified locally |
| Windows SDK | Không có `C:\Program Files (x86)\Windows Kits` | MISSING | Verified locally |
| Windows SDK version yêu cầu | ≥ `10.0.20348.0`, khuyến nghị Windows 11 SDK `26100` | MISSING | Verified from official documentation |
| MSVC Spectre-mitigated libs | Không có (thuộc VS components) | MISSING | Verified from official documentation |
| CMake | Không có trong PATH | MISSING (bắt buộc bởi 1 dependency) | Verified locally + Verified from official documentation |
| Ninja | Không có | NOT_REQUIRED (Zed dùng cargo) | Verified locally |
| Git | `2.41.0.windows.1` | AVAILABLE | Verified locally |
| Node.js | Có (`C:\Program Files\nodejs\node.exe`) | NOT_REQUIRED (chỉ cần cho một số script/extension tooling) | Verified locally |
| Python | Có (Windows Store Python 3.13) | NOT_REQUIRED | Verified locally |
| PowerShell | Có (dùng cho `script/*.ps1`, `bundle-windows.ps1`) | AVAILABLE | Verified locally |


## 4. Bảng tổng hợp phân loại

| Phân loại | Hạng mục |
| :--- | :--- |
| AVAILABLE | Windows 11 64-bit, CPU 20 core, RAM 16 GB, GPU Intel + driver 2026, DirectX 11, Vulkan 1.4 loader, disk ~718 GB trống (C: + D:), rustc/cargo/rustup, Git, PowerShell |
| MISSING | Visual Studio Build Tools (MSVC x64/x86 + Spectre libs), Windows SDK ≥ 10.0.20348, `cl.exe`/`link.exe`/`rc.exe` MSVC, CMake, Rust toolchain `1.100.0`, long path support |
| INCOMPATIBLE | rustup default host `x86_64-pc-windows-gnu` (Zed yêu cầu MSVC) |
| NOT_REQUIRED | Ninja, Node.js, Python (với build Zed), Vulkan runtime (nếu giữ renderer DirectX 11) |
| UNKNOWN | Ảnh hưởng thực tế của build `libwebrtc`/`aws-lc-sys` trên máy này (chưa build, chưa xác minh) |

## 5. Kết luận audit

- Phần cứng vượt yêu cầu tối thiểu cho IDE native dùng GPUI; iGPU Intel với driver mới hỗ trợ DirectX 11 feature level 11.x là đủ.
- Toàn bộ chuỗi **native build toolchain đang thiếu** (MSVC + Windows SDK + CMake + host toolchain MSVC). Đây là blocker của pha build, không phải blocker của nghiên cứu kiến trúc.
- Không có thay đổi cấu hình hệ thống nào được thực hiện trong task này.
