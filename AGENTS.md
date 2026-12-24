# AGENTS.md

## Commands
- **Build**: `cargo build` or `cargo check`
- **Lint**: `make lint` (runs `cargo clippy --all-targets -- -D warnings`)
- **Format**: `make format` (uses nightly: `cargo +nightly fmt`)
- **Test all**: `cargo test`
- **Test single**: `cargo test <test_name>` or `cargo test <module>::<test_name>`
- **Run**: `cargo run` (requires decrypted config at `etc/cfg/conf.json`)

## Architecture
Layered Rust/Axum REST API with SeaORM (MySQL). Structure:
- `src/config/` - App settings, loaded from encrypted JSON via SOPS
- `src/domain/` - Data access layer (repositories)
- `src/entity/` - SeaORM entity definitions
- `src/handler/http/` - Axum HTTP handlers/routes
- `src/usecase/` - Business logic layer
- `src/state/` - App state (DB, JWT secret)
- `src/helper/` - Shared utilities

## Code Style
- Rust 2024 edition, format with nightly rustfmt
- Imports: group by std → external → crate (see `rustfmt.toml`)
- Use `thiserror` for error types, `async-trait` for async traits
- API docs and request validation come from handler types via the [`pakta`](https://github.com/adiatma85/pakta) crate, pinned by `rev` in `Cargo.toml` (see the `openapi-docs` skill)

## Commits
Commit messages and PR titles decide the next version, so choose the type carefully:
- `feat!:`, `fix!:` or a `BREAKING CHANGE:` footer: **major** release, even below 1.0. Ask the user before using one.
- `feat:`: minor release. Anything else: patch release.
- The staging version also searches commit bodies. Don't write `!:`, `BREAKING CHANGE` or "feat" (even inside "feature") in a body unless you mean that bump.

## Rust Skill
`.agents/skills/rust-skills` is a pinned third-party skill. Don't edit it; see its `UPSTREAM.md`.
- Focus on the `err-`, `async-`, `num-`, `type-`, `serde-`, `obs-`, `pat-` and `test-` rules. Skip `unsafe-`, `macro-`, `opt-` and `mem-` unless the task needs them.
- This repository's conventions win on conflict:
  - `Arc<dyn Trait>` with `async-trait` between layers, not generics or native `async fn` in traits
  - `thiserror` for errors, not `anyhow`
  - Modules organized by layer, not by feature
  - GitHub Actions pinned to commit SHAs, not tags
