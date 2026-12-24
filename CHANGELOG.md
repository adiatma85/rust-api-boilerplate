# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.2.0](https://github.com/adiatma85/rust-api-boilerplate/compare/v1.1.0...v1.2.0) - 2026-12-24

### <!-- 0 -->🚀 Features

- *(logger)* log the method, path and status of each request ([#128](https://github.com/adiatma85/rust-api-boilerplate/pull/128))

### <!-- 5 -->♻️ Refactor

- *(openapi)* use the pakta crate instead of src/openapi ([#130](https://github.com/adiatma85/rust-api-boilerplate/pull/130))

## [1.1.0](https://github.com/adiatma85/rust-api-boilerplate/compare/v1.0.0...v1.1.0) - 2026-12-24

### <!-- 0 -->🚀 Features

- *(card)* sort the card list and refuse unfiltered writes ([#125](https://github.com/adiatma85/rust-api-boilerplate/pull/125))

### <!-- 3 -->⚙️ CI/CD

- remove the temporary major version override ([#124](https://github.com/adiatma85/rust-api-boilerplate/pull/124))

### <!-- 4 -->📝 Docs

- license the project under MIT ([#126](https://github.com/adiatma85/rust-api-boilerplate/pull/126))

## [1.0.0](https://github.com/adiatma85/rust-api-boilerplate/compare/v0.3.0...v1.0.0) - 2026-12-24

### <!-- 0 -->🚀 Features

- [**breaking**] generate OpenAPI docs and validation from handler types ([#119](https://github.com/adiatma85/rust-api-boilerplate/pull/119))

### <!-- 1 -->🐛 Fixes

- *(docker)* stop shipping the decrypted config in the image ([#120](https://github.com/adiatma85/rust-api-boilerplate/pull/120))

### <!-- 2 -->🧹 Chores

- *(skills)* add pinned rust-skills for agents ([#117](https://github.com/adiatma85/rust-api-boilerplate/pull/117))

### <!-- 3 -->⚙️ CI/CD

- bump the major version for breaking changes below 1.0 ([#123](https://github.com/adiatma85/rust-api-boilerplate/pull/123))
- check formatting, pinned actions and test code ([#122](https://github.com/adiatma85/rust-api-boilerplate/pull/122))
- skip runs that can't be affected by the change ([#121](https://github.com/adiatma85/rust-api-boilerplate/pull/121))
- bring back emoji sections in release notes ([#116](https://github.com/adiatma85/rust-api-boilerplate/pull/116))

## [0.3.0](https://github.com/adiatma85/rust-api-boilerplate/compare/v0.1.0...v0.3.0) - 2026-12-24

### Added

- *(logger)* add logger helper ([#87](https://github.com/adiatma85/rust-api-boilerplate/pull/87))

### Fixed

- repair card endpoints and upgrade SeaORM and jsonwebtoken ([#108](https://github.com/adiatma85/rust-api-boilerplate/pull/108))
- *(deps)* update rust-minor-updates ([#93](https://github.com/adiatma85/rust-api-boilerplate/pull/93))

### Other

- release from the version in Cargo.toml with release-plz ([#114](https://github.com/adiatma85/rust-api-boilerplate/pull/114))
- Revert "chore(ci): sync Cargo.toml version with automated release tags ([#95](https://github.com/adiatma85/rust-api-boilerplate/pull/95))" ([#96](https://github.com/adiatma85/rust-api-boilerplate/pull/96))
- *(ci)* sync Cargo.toml version with automated release tags ([#95](https://github.com/adiatma85/rust-api-boilerplate/pull/95))
- *(skills)* skills for agents ([#94](https://github.com/adiatma85/rust-api-boilerplate/pull/94))
- *(deps)* bump the cargo group across 1 directory with 2 updates ([#91](https://github.com/adiatma85/rust-api-boilerplate/pull/91))
- *(deps)* bump rustls-webpki in the cargo group across 1 directory ([#89](https://github.com/adiatma85/rust-api-boilerplate/pull/89))
- *(deps)* update mysql docker tag to v8.4.9 ([#90](https://github.com/adiatma85/rust-api-boilerplate/pull/90))
