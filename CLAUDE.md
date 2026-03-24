# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What This Is

sysmod — a catalog-first architecture description tool in Rust. Define deployed systems as structured TOML catalogs, then derive diagrams, documentation, and audit artifacts from the model.

## Build & Test Commands

```bash
cargo check                          # type-check
cargo clippy                         # lint (all+pedantic+nursery enabled)
cargo test                           # run all tests
cargo test <test_name>               # run a single test
cargo test <test_name> -- --nocapture  # run with stdout visible
cargo run -- init                    # create a new catalog (sysmod.toml)
cargo run -- zone add internet --description "Public network"  # CLI usage
```

## Lint Configuration

Edition 2024. Clippy runs with `all`, `pedantic`, and `nursery` at warn level. `unsafe_code` is forbidden. `module_name_repetitions` and `must_use_candidate` are allowed. Fix all clippy warnings before committing.

## Architecture

Single TOML catalog file (`sysmod.toml` by default, overridable via `SYSMOD_CATALOG` env var or `--catalog` flag). The catalog contains five entity types as keyed tables: `[zones]`, `[actors]`, `[resources.*]`, `[connections.*]`, `[protocols]`. All entities use `BTreeMap` for deterministic ordering and git-friendly diffs.

### Module layout

- **`catalog/`** — `Catalog` struct, entity types (`Zone`, `Resource`, `Actor`, `Connection`, `Protocol`), TOML load/save, validation, shared helpers (`build_meta`, `merge_meta`)
- **`zone/`** — zone CRUD commands (add/edit/remove/list)
- **`resource/`** — resource CRUD commands
- **`actor/`** — actor CRUD commands
- **`connection/`** — connection CRUD commands
- **`protocol/`** — protocol CRUD commands
- **`cli/`** — clap derive definitions. `EntityCommand<A>` generic enum provides consistent add/edit/remove/list subcommands
- **`paths.rs`** — catalog path resolution. `SYSMOD_CATALOG` env var overrides the default

### Key patterns

- **Keyed tables** — entities use TOML keyed table syntax (`[resources.api]`) matching `Cargo.toml` conventions. The key IS the entity ID.
- **`SYSMOD_CATALOG`** env var: integration tests should use `tempfile::TempDir` and set this to isolate test state.
- **Generic `EntityCommand<A>`**: all entity types share the same add/edit/remove/list subcommand structure via a generic enum parameterized by per-entity args.
- **Meta as `BTreeMap<String, toml::Value>`**: freeform key-value metadata. Set via repeatable `--meta key=value` CLI flags. Edit merges keys (does not replace the whole map).

## Code Rules

- **No `unwrap()`** in non-test code. Use `if let`, `let-else`, `?`, or `expect()` with a descriptive message instead.

## Design

See DESIGN.md for full design decisions, including model shape, naming conventions, overlay/environment system, trait extension mechanism, and CLI command surface.

Example catalogs are in `catalogs/` (augur, builds, grimly, harken).
