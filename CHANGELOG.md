# Changelog

All notable changes to Sylphid Browser will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-25 (Phase 1: Core Browser)

- Connected Svelte 5 UI shell to Chromium/CEF multi-tab `BrowserView`s via local IPC and Alloy runtime style.
- Added frameless Windows 11 rounded-corner window with integrated tab-strip controls, dragging, and embedded Sylphid icon.
- Added `storage` crate (`rusqlite` SQLite profile DB + separately versioned `settings.json` with `v1`->`v2` migration tests).
- Added `updater` crate, ADR 0007, Nightly CI workflow (`.github/workflows/nightly.yml`), 100-site compatibility list (`tests/compat/`), and cold-start/memory benchmarks (`scripts/bench.ps1`).

## [0.0.0] - Phase 0

- Initial repository setup, Cargo workspace (`engine` + `sylphid`), Svelte + TypeScript UI skeleton, and CI workflows.
