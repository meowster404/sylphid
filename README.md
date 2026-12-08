# Sylphid Browser

An open-source, privacy-focused browser built in Rust on Chromium (via CEF), with a TypeScript & Svelte interface.

## Status

**Phase 0 (Prototype & Spikes)** — Early foundation. Not ready for daily use yet.

## Stack

- **Core / App:** Rust (`crates/sylphid`)
- **Browser Engine:** Chromium via CEF, abstracted behind `crates/engine`
- **UI:** TypeScript + Svelte (`ui/`)
- **License:** [MPL-2.0](./LICENSE)

## Local Development (Windows)

```powershell
# 1. Load project-local Rust environment (if using .dev/)
. .\.dev\env.ps1

# 2. Verify prerequisites
.\check-env.ps1

# 3. Rust checks
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace

# 4. UI checks
pnpm --dir ui install
pnpm --dir ui check
pnpm --dir ui test
```

## Contributing & Security

- See [CONTRIBUTING.md](./CONTRIBUTING.md) for workflow and commit conventions.
- See [SECURITY.md](./SECURITY.md) for reporting vulnerabilities.
- Architecture Decision Records live in [docs/decisions/](./docs/decisions/).
