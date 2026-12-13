# SOURCE_INTEGRITY_AUDIT — M0-RECOVERY-001

## Kết luận hiện tại

Foundation Orbit native không có trong checkout hiện tại và chưa tìm thấy candidate local có provenance đủ để khôi phục an toàn. `orbit_agent` được bảo toàn bằng backup hash-verified. Trạng thái restoration: `NOT_POSSIBLE` trong task này.

## REBUILD-001 superseding outcome

Kết luận trên là historical evidence của `M0-RECOVERY-001`. Với Product Owner authorization tại `REBUILD-001`, foundation đã được tải lại từ official Zed `v1.31.0` và revision `d62d34e7670e83f6972ce583a54530bab66e8d9e`, sau đó tích hợp `orbit_agent` bằng manifest changes tối thiểu. Chi tiết provenance và verification nằm trong `docs/archive/reports/REBUILD-001.md` và `docs/architecture/SOURCE_INVENTORY.md`.

## Repository identity

| Hạng mục | Evidence |
| :--- | :--- |
| Project root | `D:\projects\orbit_ide` |
| Git root | `D:/projects/orbit_ide` |
| Branch | `main` |
| HEAD | `c9049f0730c359554ff40b7ef2a862811881f8d4` |
| Remote alignment | `main...origin/main` tại thời điểm audit |
| Local commits | 1 commit; HEAD là initial commit |
| Worktrees | Chỉ worktree hiện tại |
| Sparse checkout | Không bật |
| Submodules | Không có |
| `.gitignore` | Không tồn tại |
| Git stash | Không có entry |

## Current native inventory

Trước audit, `native/` chỉ có minimal workspace do `RECOVERY-DOMAIN-001` tạo:

- `native/Cargo.toml`
- `native/crates/orbit_agent/Cargo.toml`
- `native/crates/orbit_agent/src/{checkpoint,failure,journal,orbit_agent,recovery}.rs`
- `native/crates/orbit_agent/tests/recovery_tests.rs`

Không có `native/rust-toolchain.toml`, upstream `native/Cargo.lock` hoặc các crate foundation khác. Sau standalone validation, `native/Cargo.lock` và `native/target/` được Cargo tạo cho minimal workspace; chúng không phải upstream foundation artifacts.

## Hash-verified preservation

Backup: `D:\projects\orbit_ide\.tmp\M0-RECOVERY-001-backup-01`

| File | SHA-256 |
| :--- | :--- |
| `native/Cargo.toml` | `FA03A421801FC11C98CAAAADE0C27A5BE46CF34A7AFA0195CC3A63C679439AF9` |
| `native/crates/orbit_agent/Cargo.toml` | `E68BAE8F559B88EB66A04B22E464735244DFD57358A75E2D0A607D6962F359CA` |
| `native/crates/orbit_agent/src/checkpoint.rs` | `4EF412D61EA66F395C18A0D2D3C7E943F8203B31241A094B7786D261EEF0B2AB` |
| `native/crates/orbit_agent/src/failure.rs` | `E498D2B30321AA36A7852221F89FDC6E128E255B241FBE7D2C903FA3998FDC2E` |
| `native/crates/orbit_agent/src/journal.rs` | `C785AFABF4CC7E7E5C3AB7C6AD114274AD96DEE4D5F86CD1A0F7B333278C832E` |
| `native/crates/orbit_agent/src/orbit_agent.rs` | `DB5F20E7614871C07D0B4349FD4FBFF29E07A8D34475E48FF3DD3E051D946E5A` |
| `native/crates/orbit_agent/src/recovery.rs` | `7A292523A84EC0968908E7307F224786A84C92E4078B9D10D4E60CF998A7FE84` |
| `native/crates/orbit_agent/tests/recovery_tests.rs` | `235D55E5BF47D1F1FCBF80637486322FD9CB6FC54BF1C8780655C4620ECE1976` |

Current hashes match the backup hashes after validation.

## Discovery result

- `git ls-files native`: no tracked files.
- `git ls-files --others --ignored native`: no ignored native files.
- Current Git history has no native path and no text search hit for `orbit_core` or `native/Cargo.toml`.
- Local worktree inventory has no alternate checkout.
- Unreachable Git trees were checked for expected native/orbit/Cargo paths; no matching tree was found.
- Known research path `D:\HAUBP\research\zed-v1.31.0` from historical docs does not exist.
- No project-specific backup candidate was located within the scoped paths.

## Root-cause classification

Primary classification: `SOURCE_UNAVAILABLE`.

Possible contributing classification: `UNTRACKED_SOURCE_NOT_TRANSFERRED`, because historical reports describe a local fork while the only Git commit contains no native path and the current native directory is untracked. Exact deletion/transfer event is not proven and is intentionally not asserted.

## Expected foundation missing

- Upstream Zed v1.31.0 workspace at revision `d62d34e7670e83f6972ce583a54530bab66e8d9e`.
- `native/Cargo.lock` with upstream provenance.
- `native/rust-toolchain.toml`.
- Upstream crates and assets, including `zed`, `gpui`, `editor`, `workspace`, `paths` and the remaining workspace members.
- `native/crates/orbit_core/`.
- `native/crates/orbit_models/`.
- `native/crates/orbit_tasks/`.
- Upstream license files and full workspace manifest/dependency configuration.

## Validation boundary

Minimal workspace validation succeeded:

- `cargo metadata --format-version 1 --no-deps`: exit `0`, one workspace member (`orbit_agent`).
- `cargo check -p orbit_agent`: exit `0`.
- `cargo test -p orbit_agent`: exit `0`, 8 tests passed.

These are standalone results only. Full workspace validation remains not verified and cannot pass until the pinned foundation is supplied.
