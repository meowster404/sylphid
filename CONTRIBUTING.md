# Contributing to Sylphid Browser

Thank you for your interest in contributing to Sylphid!

## Development Workflow

- **Trunk-based:** `main` is always releasable. Work on short-lived branches and open pull requests so CI runs on every change.
- **Conventional Commits:** Use `feat:`, `fix:`, `chore:`, `docs:`, `test:`, `ci:` prefixes so changelogs and releases can be automated.
- **Architecture Decision Records:** Significant technical decisions (e.g., Phase 0 spikes) are documented in `docs/decisions/`.
- **UI Color Tokens:** All UI colors and themes must live exclusively in `ui/src/lib/colors.css`—do not hardcode hex/rgb/rgba/hsl/oklch color literals in other UI files.

## Running Checks Locally

```powershell
# Rust
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cargo deny check

# UI (from ui/ or using pnpm --dir ui)
pnpm --dir ui lint
pnpm --dir ui check
pnpm --dir ui test
```

## License

By contributing, you agree that your contributions will be licensed under the [MPL-2.0](./LICENSE).
