# Contributing to Orbit IDE

Start with a behavior you can reproduce. For example, does stopping a queued task leave a second task waiting forever? A short reproduction and an assertion about the final state are useful even if you have not found the fix.

Use [issues](https://github.com/bphau121020/orbit-ide/issues/new/choose) for bugs and small improvements. Discuss changes to permissions, persistence, dependencies or UI direction before implementing them. For suspected vulnerabilities, follow [SECURITY.md](SECURITY.md).

## Check a change

From the repository root, run `pwsh -NoProfile -File ./scripts/check-core.ps1`. It reads the [Rust pin](native/rust-toolchain.toml), enters `native/`, and checks `orbit_core`, `orbit_models` and `orbit_tasks` with rustfmt, Clippy and tests. It uses one Cargo job and keeps its output in `native/target/orbit-core/`. Use `-Offline` only with a populated Cargo cache. Rustup, the pinned compiler, rustfmt, Clippy and a linker must already be available.

[GitHub Actions](.github/workflows/core.yml) runs the same core checks on Ubuntu for pull requests and pushes to `main`. It also checks the GPL copy and parses the browser scripts for syntax errors. A green run covers this scope only. Windows builds, desktop interactions, browser automation and provider calls require separate evidence.

| If your change touches | Verify locally |
| --- | --- |
| Documentation or templates | Open local links, check the rendered Markdown and inspect the staged diff. |
| Routing, quota or tasks | Run the core checks. Cover the allowed path and one denied or interrupted path. |
| Runtime, provider adapters, CLI or persistence | Run the affected tests below. Include restart or cancellation when state can change. |
| Native editor, Agent or Review | Build the desktop client. Reproduce with a disposable profile and check unsaved edits, resize and restart. |
| Control Center | Run the Rust tests. For browser changes, also run the opt-in browser fixture below. |

## Build on Windows

Use an x64 Visual Studio developer shell. Install Git, rustup, MSVC x64/x86 tools and matching Spectre libraries, Windows SDK 10.0.20348.0 or newer, and CMake. The [upstream Windows guide](native/docs/src/development/windows.md#dependencies) lists component details. Use **this** checkout for Orbit.

From the repository root, prepare the pinned toolchain if missing, then enter the native workspace so Cargo reads [its configuration](native/.cargo/config.toml).

```powershell
rustup toolchain install 1.100.0-x86_64-pc-windows-msvc --profile minimal --component rustfmt,clippy
Set-Location native
```

Choose the client you need. Both executables are named `orbit.exe`. Keep the CLI in its own target directory to avoid replacing the IDE.

```powershell
cargo +1.100.0-x86_64-pc-windows-msvc build --locked -p orbit_cli --bin orbit --target-dir target/orbit-cli-dev -j 1
cargo +1.100.0-x86_64-pc-windows-msvc build --locked -p zed --bin orbit -j 1
```

| Client | Cargo package | Default path relative to `native/` |
| --- | --- | --- |
| Desktop IDE | `zed` | `target/debug/orbit.exe` |
| Standalone CLI | `orbit_cli` | `target/orbit-cli-dev/debug/orbit.exe` |

The full editor has a large dependency graph. Keep incremental caches. If the linker reports missing Spectre libraries, match them to the active MSVC toolset. Do not disable the check.

## Try a local session

Use a fresh PowerShell window in `native/`. This walkthrough creates a unique profile under the temporary directory and leaves it available for inspection. Use only sample data. Close the shell when finished to discard its environment variables.

```powershell
$env:ORBIT_PROFILE = (New-Item -ItemType Directory -Path (Join-Path $env:TEMP "orbit-demo-$([guid]::NewGuid())")).FullName
$env:ORBIT_PROFILE_MODE = 'disposable'
$env:ORBIT_REQUIRE_DISPOSABLE_PROFILE = '1'
$env:ORBIT_OFFLINE_PROVIDER_FIXTURE = $null
$env:ORBIT_LIVE_PROVIDER = $null
$cli = (Resolve-Path .\target\orbit-cli-dev\debug\orbit.exe).Path
& $cli status
& $cli chat
```

At the Orbit prompt, enter the following lines.

```text
/mode plan
Describe how to test cancellation.
/history
/exit
```

Back in PowerShell, run `& $cli sessions`. The new process should list one Plan session with one turn. This demonstrates local persistence. No model was selected and an empty response is expected.

To inspect the same profile in the IDE after the CLI exits, use `.\target\debug\orbit.exe --user-data-dir "$env:ORBIT_PROFILE"` in the same shell. Only one runtime may own a profile at a time. If the profile is busy, close its owner normally. Never delete a lock or database to force access.

## Run focused checks

Run these from `native/`. Pick the smallest relevant command during development. Before merging a change that crosses the runtime boundary, run the six-crate suite and any affected client tests.

```powershell
cargo +1.100.0-x86_64-pc-windows-msvc test --locked -j 1 -p orbit_agent --test recovery_tests
cargo +1.100.0-x86_64-pc-windows-msvc test --locked -j 1 -p orbit_agent --test tool_permissions_tests
cargo +1.100.0-x86_64-pc-windows-msvc test --locked -j 1 -p agent_ui --lib test_native_review_uses_deterministic_agent_worker_fixture
cargo +1.100.0-x86_64-pc-windows-msvc test --locked -j 1 -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent -p orbit_store -p orbit_cli -- --test-threads=2
```

For the browser fixture, use a shell where Node can resolve `playwright` and Chromium is available. Set `ORBIT_TEST_CHROMIUM` to the browser executable if needed. The fixture starts a loopback server and uses a synthetic credential store and catalog.

```powershell
$env:ORBIT_CONTROL_CENTER_BROWSER_TEST = '1'
try {
    cargo +1.100.0-x86_64-pc-windows-msvc test --locked -j 1 -p orbit_agent --lib control_center::tests -- --test-threads=2
} finally {
    $env:ORBIT_CONTROL_CENTER_BROWSER_TEST = $null
}
```

Without that flag the Rust suite does not launch Playwright. A passing fixture does not verify a real provider's credentials, free quota or live inference.

## Submit a pull request

1. Fork the repository, clone your fork and branch from current `main`. For example, run `git switch -c fix/cancel-queue`.
2. Keep the change focused. Add a regression test when fixing behavior. Preserve component licenses and explain any lockfile changes.
3. Review `git status --short`, stage the intended paths and run `git diff --cached --check` followed by `git diff --cached`. Exclude build metadata, screenshots with personal information, profiles, keys, codes and logs.
4. Commit with a summary of the behavior change. Push the branch to your fork with `git push -u origin HEAD` and open a pull request against `bphau121020/orbit-ide:main`.
5. Fill out the [PR checklist](.github/pull_request_template.md). Separate local tests, simulated responses and live observations. State what you could not run.

## Maintainer review

Reproduce the issue, check the relevant trust boundaries and verify the fix at the submitted commit. For database or tool changes, interrupt and reopen a disposable session before accepting the result. Review CI failures before rerunning. If a check was skipped, record the gap explicitly.

A merge updates development source. A binary release needs its own acceptance decision, including Windows runtime evidence, licensing notices, package contents, checksums and a clean-profile smoke test. This workflow has no deployment or publishing step.
