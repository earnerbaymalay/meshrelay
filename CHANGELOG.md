# Changelog

All notable changes to MeshRelay will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Target for v1.0.0
- Signed relay-to-relay forwarding verification using peer `public_key`
- Public relay discovery & health tracking
- Mobile client and local BLE / Wi-Fi Direct mesh sync integration

## [0.1.0] - 2026-12-04

### Added
- **Relay Daemon (`meshrelay-daemon`)**: Axum + SQLite store-and-forward ciphertext relay (`/api/v1/register`, `/api/v1/messages`, `/api/v1/messages/{id}/ack`, `/api/v1/relay/forward`, `/api/v1/relay/peers`, `/api/v1/health`).
- **Configurable Local-First Runtime**: `relay_url` config option (default `http://127.0.0.1:8080`), `MESHRELAY_RELAY_URL` environment override, `--relay-url` CLI flag, and automatic local-first fallback when `config.toml` is omitted.
- **Web Reader (`web-reader/index.html`)**: Zero-dependency Web Crypto AES-GCM browser decryptor supporting `?relay=` / `#relay=` configuration, `window.location.origin` self-hosted detection, interactive relay URL input, and GitHub Pages deployment.
- **Documentation & CI**: Mermaid protocol sequence diagram in `README.md`, `USAGE.md`, `TROUBLESHOOTING.md`, and Rust CI (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`).
- **Unit & Handler Tests**: In-memory SQLite persistence tests and API handler tests covering registration, store/fetch/ack, health, and peer-authenticated forwarding.

### Changed
- Relicensed repository under Apache-2.0 with `NOTICE` attribution terms.
- Standardized project branding to `MeshRelay` and replaced hardcoded placeholder relay URLs with configurable local-first defaults (`http://127.0.0.1:8080`, `MESHRELAY_RELAY_URL`, `?relay=`, and `window.location.origin`).
