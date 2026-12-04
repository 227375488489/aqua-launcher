# Stability, Mirror and Release Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Release Aqua Launcher 0.0.15 with resilient Modrinth access, bounded long-session logging, and a more polished professional interface.

**Architecture:** Keep the existing Tauri 2 and framework-free UI. Centralize Modrinth endpoints behind a mirror-first helper with official fallback, fix resource growth at the existing log boundary, and refine existing components without replacing the application.

**Tech Stack:** Rust 1.82+, Tauri 2, HTML/CSS/JavaScript, GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-04-stability-mirror-release-design.md`

## Global Constraints

- Mirror base: `https://modrinth.black`; official Modrinth is fallback only.
- Do not claim the unobserved long-play crash is fixed; fix confirmed resource growth and report remaining diagnosis needs.
- No new frontend framework or unnecessary dependency.
- Preserve user settings, profiles, themes, and existing command interfaces.
- Version: `0.0.15` (`0.0.15-beta` in Cargo); tag `v0.0.15`.
- Verify Rust checks/tests and rendered UI before publishing.

## Review Focus

- Mirror 403/timeout: requests must fall back without breaking installs.
- Invalid cached files: same-size corrupt files must not be trusted silently.
- Sustained game output: console DOM and state must remain bounded.
- Narrow windows and long labels: primary navigation and Play must remain reachable.
- Nonzero game exit: status must be visibly an error, not success.

---

### Task 1: Resilient Modrinth access

**Files:**
- Create: `src-tauri/src/mc/modrinth.rs`
- Modify: `src-tauri/src/mc/mod.rs`, `src-tauri/src/mc/mods.rs`, `src-tauri/src/mc/modpack.rs`, `src-tauri/src/mc/project.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/net.rs`

**Interfaces:**
- Produces: `modrinth::api(path: &str) -> String`, `modrinth::official_api(path: &str) -> String`, and async JSON request fallback used by Modrinth callers.
- Keeps existing public command signatures unchanged.

- [ ] Add unit tests for mirror/official URL construction and same-size SHA-1 validation behavior.
- [ ] Run the focused Rust tests and confirm they fail before implementation.
- [ ] Implement mirror-first endpoint construction and official fallback on transport/HTTP/JSON failure; do not bypass TLS or DDoS protection.
- [ ] Replace hardcoded official API call sites; verify existing cached downloads by SHA-1 when supplied, not only length.
- [ ] Run `cargo fmt --check` and `cargo test` in `src-tauri`.
- [ ] Commit `fix: add resilient Modrinth mirror access`.

### Task 2: Long-session stability and diagnostics

**Files:**
- Modify: `ui/app.js`, `src-tauri/src/commands.rs`

**Interfaces:**
- Keeps `game://log`, `game://started`, and `game://exit` payloads compatible.

- [ ] Add a small Node assertion/test for the log cap behavior (300 state entries and at most 300 rendered lines).
- [ ] Run it against the current behavior and confirm the DOM-cap assertion fails.
- [ ] Bound console DOM nodes in `appendLog`; mark nonzero exits as errors and preserve exit codes.
- [ ] Add concise process exit diagnostics using existing paths/logging facilities only where needed; do not introduce speculative JVM changes.
- [ ] Run the Node check plus `cargo check` and record that the actual multi-hour game exit remains un reproduced.
- [ ] Commit `fix: bound game logs during long sessions`.

### Task 3: Professional launcher UI refinement

**Files:**
- Modify: `ui/index.html`, `ui/styles.css`, `ui/app.js`, `design/DESIGN.md` only as needed.

**Interfaces:**
- Preserve existing element IDs, `data-*` handlers, settings keys, themes, and layouts.

- [ ] Inspect rendered Home, Discover, Instances, Settings, and Pack at 1280×820; capture current overflow/hierarchy issues.
- [ ] Refine spacing, typography, card hierarchy, button states, toolbar wrapping, and responsive navigation using the existing design tokens.
- [ ] Check 375/768/1280/1920 widths, keyboard focus, reduced motion, long labels, and the primary Play flow.
- [ ] Run `node --check ui/app.js`; record screenshots/console results and fix regressions introduced by this slice.
- [ ] Commit `feat: polish launcher interface`.

### Task 4: Release 0.0.15 and updater

**Files:**
- Modify: `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, `ui/index.html`, release documentation/workflow only if required.

- [ ] Update all displayed and packaged versions to 0.0.15; inspect updater endpoint/signature configuration against the existing Tauri setup.
- [ ] Run `cargo fmt --check`, `cargo check`, `cargo test`, and `node --check ui/app.js`.
- [ ] Build the Windows release locally if feasible within the environment; otherwise trigger the existing tagged cross-platform GitHub Actions build and inspect its result.
- [ ] Commit release changes, push main, create and push annotated tag `v0.0.15`.
- [ ] Verify the GitHub release contains installable assets and updater metadata; publish links plus measured checks and remaining risks.
