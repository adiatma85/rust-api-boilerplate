# Rust API Boilerplate

This repository contains a REST API service built with **Rust**, **Axum**, and **SeaORM**. It follows a Clean Architecture pattern and features interactive API documentation via **Swagger UI** (Utoipa).

## 🏗️ Architecture

The project is structured using a layered architecture:
- **`src/config/`**: Application configuration (loaded via SOPS).
- **`src/domain/`**: Data access layer (repositories).
- **`src/entity/`**: Database entities (SeaORM).
- **`src/handler/`**: HTTP handlers and routes (Axum).
- **`src/usecase/`**: core business logic.
- **`src/state/`**: Application state management.
- **`src/helper/`**: Shared utilities.

## 📋 Pre-requisites

Before starting, ensure you have the following installed:
- **[Docker](https://www.docker.com/)**: Required to run the MySQL database.
- **[Rust](https://www.rust-lang.org/)**: Minimal version supporting Edition 2024 (Nightly is recommended for formatting).

## 🚀 Getting Started

Follow these steps to set up the project locally.

### 1. Initialize the Project
Run the following command to install necessary tools (like SOPS, Ratchet) and setup git hooks:
```bash
make init
```

### 2. Configuration
You need to configure the application before running it.
- Copy the template, then set your database values and `creds.jwt_secret` (the app won't start while it is empty):
  ```bash
  cp etc/tpl/conf.template.json etc/cfg/conf.json
  ```
- Environment variables override the file: `APP__DATABASE__HOST` sets `database.host`.
- **Note**: If you have access to the encrypted secrets, you can decrypt the local configuration using:
  ```bash
  make decrypt-local
  ```

### 3. Database Migration
Ensure your MySQL database is running and apply the migrations located in:
```text
docs/sql/init.sh
```

### 4. Run the Application
Once configured, you can start the application with:
```bash
make run
```

### Run the Docker Image
The published image only contains the placeholder settings from `etc/tpl/conf.template.json`. Pass your own values when you start it:
```bash
docker run -p 8080:8080 \
  -e APP__DATABASE__HOST=host.docker.internal \
  -e APP__DATABASE__PASSWORD=<password> \
  -e APP__CREDS__JWT_SECRET=<secret> \
  ghcr.io/adiatma85/rust-api-boilerplate:latest
```
You can also mount a config file at `/project/etc/cfg/conf.json`.

## 🛠️ Essential Make Commands

The `makefile` provides several commands to streamline development:

### Development
- **`make init`**: Initialize the project (install tools, setup hooks).
- **`make run`**: Run the application (`cargo run`).
- **`make check`**: check the code and workflow pins.
- **`make test`**: Run all unit tests.
- **`make clean`**: Clean up build artifacts and tools.

### Code Quality
- **`make lint`**: Run clippy lints (`cargo clippy --all-targets -- -D warnings`).
- **`make format`**: Format code using nightly rustfmt (`cargo +nightly fmt`).
- **`make format-check`**: Check code formatting without modifying files.
- **`make sort`**: Sort dependencies in `Cargo.toml`.

### Configuration (SOPS)
- **`make decrypt-local`**: Decrypt `conf.local.enc.json` to `conf.json` for local use.
- **`make encrypt-local`**: Encrypt `conf.json` to `conf.local.enc.json`.
- **`make conf-local`**: Safely edit the local encrypted configuration.
*(Replace `local` with `staging` or `prod` for other environments)*

### Tools
- **`make install-tools`**: Install required binaries (age, sops, ratchet) to `./bin`.
- **`make ratchet-check`**: Check if GitHub Actions workflows are pinned.
- **`make ratchet-update`**: Pin GitHub Actions workflows to the latest SHAs.

## 🚢 Releasing

`Cargo.toml` holds the version. [release-plz](https://release-plz.dev) keeps it up to date, so don't edit it by hand.

1. Merge pull requests to `main` with [conventional commit](https://www.conventionalcommits.org) titles. A merge that changes the app or its image publishes a staging pre-release (`vX.Y.Z-rc.N`).
2. release-plz opens a release pull request that updates `Cargo.toml`, `Cargo.lock` and `CHANGELOG.md`, and refreshes it as more changes land. Commits like `ci:`, `docs:` and `chore:` don't open one on their own.
3. Merge the release pull request to publish. `release.yaml` builds that commit, tags it `vX.Y.Z` and creates the GitHub release and Docker image.

A breaking change (`feat!:`, `fix!:` or a `BREAKING CHANGE:` footer) bumps the major number, even below 1.0. `feat:` bumps the minor number and anything else bumps the patch number.

**Repository setup:** in Settings → Actions → General, turn on "Allow GitHub Actions to create and approve pull requests". GitHub does not start CI on pull requests opened with the default token. To get CI on the release pull request, add a `RELEASE_PLZ_TOKEN` secret: a fine-grained token with read and write access to Contents and Pull requests.

If a release build fails, run the "release" workflow manually from `main` before merging anything else.

## 📄 License

[MIT](LICENSE)
