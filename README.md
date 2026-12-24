<p align="center">
  <img src="./assets/icons/svg/sylphid-app-icon.svg" alt="Sylphid Browser Logo" width="96" height="96" />
</p>

<h1 align="center">Sylphid Browser</h1>

<p align="center">
  <strong>A fast, privacy-first, open-source browser built in Rust on Chromium (CEF) with a TypeScript &amp; Svelte 5 shell.</strong>
</p>

<p align="center">
  <a href="https://github.com/meowster404/sylphid/actions/workflows/ci.yml">
    <img src="https://github.com/meowster404/sylphid/actions/workflows/ci.yml/badge.svg" alt="CI Status" />
  </a>
  <a href="./LICENSE">
    <img src="https://img.shields.io/badge/license-MPL--2.0-0f766e.svg" alt="License: MPL-2.0" />
  </a>
  <img src="https://img.shields.io/badge/rust-1.100.1-orange.svg" alt="Rust 1.100.1" />
  <img src="https://img.shields.io/badge/ui-Svelte%205%20%2B%20TypeScript-ff3e00.svg" alt="Svelte 5 + TypeScript" />
  <img src="https://img.shields.io/badge/status-Phase%201%20(Core%20Browser)-0f766e.svg" alt="Status: Phase 1" />
</p>

---

## Preview

### Browser Shell & About Page
![Sylphid Browser Shell](./docs/images/ui-shell.png)

### First-Run Search Engine Picker
![Sylphid First-Run Search Engine Picker](./docs/images/ui-first-run.png)

---

## Why Sylphid?

- **Clean Chromium Core (`crates/engine`):** Powered by Chromium Embedded Framework (`cef 158`) behind a clean `Engine` trait boundary—no bloated background services.
- **Privacy by Design:** Built around zero default telemetry, ephemeral Private Mode (in-memory `RequestContext`), request-level blocking hooks, and encrypted DNS (DoH).
- **Developer-Friendly Roadmap:** Built-in Project Profiles (isolated cookies/storage per project), Port Dashboard, and a documented Manifest V3 extension subset planned on the road to `1.0`.
- **Customizable Svelte 5 Shell (`ui/`):** Supports `top`, `left`, `right`, and `bottom` tab bar positions, tab pinning, muting, collapsible tab groups, closed-tab restore (`Ctrl+Shift+T`), dark/light themes, History, Bookmarks, Downloads, and Settings.

---

## Current Progress

- **Pre-Development & CI:** Trunk-based workflow on `main` (rulesets + status checks), cross-OS CI matrix (`Windows`, `macOS`, `Ubuntu`), `cargo audit`, `cargo deny`, `gitleaks`, and Dependabot.
- **Phase 0 (Prototype & Spikes) — Complete:** Verified CEF window rendering, MV3 extension loading (`service_worker`, `content_scripts`, `chrome.storage`, `chrome.tabs`), request-level blocking, per-profile & Private Mode cookie isolation, DoH hooks, codec support, and baseline metrics in [docs/decisions/](./docs/decisions/README.md).
- **Phase 1 (Core Browser) — In Progress:** Svelte 5 + TypeScript UI shell implemented and tested; next up are Rust/CEF IPC wiring, SQLite migrations, auto-updater, and 100-site compatibility testing.

---

## Architecture

| Path | Purpose |
| --- | --- |
| [`crates/engine`](./crates/engine) | `Engine` trait, `EngineConfig`, `EngineError`, and CEF backend (`src/cef/`) |
| [`crates/sylphid`](./crates/sylphid) | Native Rust browser binary entrypoint |
| [`ui/`](./ui) | Svelte 5 + TypeScript browser shell (`TabStrip`, `NavBar`, panels, Vitest suite) |
| [`docs/decisions/`](./docs/decisions/README.md) | Architecture Decision Records (ADRs `0001`–`0006`) |
| [`assets/icons/`](./assets/icons/README.md) | App icons and logos (`svg`, `png`, `.ico`, `.icns`, `linux`, `web`) |

---

## Local Development (Windows)

```powershell
# 1. Load project-local Rust environment (if using .dev/)
. .\.dev\env.ps1

# 2. Verify prerequisites
.\check-env.ps1

# 3. Run the CEF prototype window
cargo run -p sylphid -- https://example.com

# 4. Preview the Svelte UI shell
pnpm --dir ui install
pnpm --dir ui dev
```

### Phase 0 Prototype CLI Flags

```powershell
# Ephemeral Private Mode (in-memory profile)
cargo run -p sylphid -- --private https://example.com

# Isolated persistent profile
cargo run -p sylphid -- --profile .\.tmp-profile https://example.com

# Request-level blocking test
cargo run -p sylphid -- --block blocked-ad.js https://example.com

# DNS-over-HTTPS (DoH)
cargo run -p sylphid -- --doh https://cloudflare-dns.com/dns-query https://example.com

# Unpacked MV3 extension + remote debugging port
cargo run -p sylphid -- --ext crates/engine/tests/fixtures/mv3-spike-ext --debug-port 9229 https://example.com
```

### Running Checks & Tests

```powershell
# Rust
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check

# UI
pnpm --dir ui format:check
pnpm --dir ui lint
pnpm --dir ui check
pnpm --dir ui test
```

---

## Contributing & Security

- Contributions are welcome! See [CONTRIBUTING.md](./CONTRIBUTING.md) for workflow and commit conventions.
- Found a security issue? Please report it privately via [SECURITY.md](./SECURITY.md).
- Post-1.0 ideas live in [ideas.md](./ideas.md).
- Licensed under the [Mozilla Public License 2.0 (MPL-2.0)](./LICENSE).
