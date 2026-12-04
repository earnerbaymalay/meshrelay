<div align="center">

# ⬡ M E S H R E L A Y
### *Encrypted Messaging & Hybrid Relay Network.*

[![Status](https://img.shields.io/badge/Status-Foundation-50fa7b?style=for-the-badge)]()
[![Privacy](https://img.shields.io/badge/Privacy-E2E_Encrypted-bd93f9?style=for-the-badge)](docs/SECURITY.md)
[![License](https://img.shields.io/badge/License-Apache--2.0-f1fa8c?style=for-the-badge)](LICENSE)

**[🌐 Web Reader](https://earnerbaymalay.github.io/meshrelay)** · **[📖 Usage Guide](USAGE.md)** · **[🔧 Troubleshooting](TROUBLESHOOTING.md)**

</div>

---

![MeshRelay](docs/media/hero.svg)

## What is MeshRelay?

**Encrypted messaging that works without both parties having the app.** Three modes: relay (store-and-forward on volunteer or self-hosted nodes), web reader (non-users get a secure browser link), and local mesh (Bluetooth/Wi-Fi Direct when offline). Relays handle only ciphertext.

---

## Quick Start

### Run a Relay

```bash
git clone https://github.com/earnerbaymalay/meshrelay.git
cd meshrelay/relay-daemon
cp config.example.toml config.toml
cargo run --release
```

By default the relay binds `0.0.0.0:8080` and advertises `http://127.0.0.1:8080`. Override the advertised URL at runtime with `MESHRELAY_RELAY_URL` or `--relay-url`:

```bash
MESHRELAY_RELAY_URL="https://relay.yourdomain.com" cargo run --release
```

### Store a Message

```bash
curl -X POST http://127.0.0.1:8080/api/v1/messages \
  -H "Content-Type: application/json" \
  -d '{"recipient_id":"user-uuid","sender_id":"sender-uuid","ciphertext":"base64-data","sender_ratchet_key":"hex-key","msg_num":1}'
```

### Web Reader

Non-users open the hosted [GitHub Pages Web Reader](https://earnerbaymalay.github.io/meshrelay) (or your self-hosted copy) with a `?relay=` target and key material in the URL fragment:

```
https://earnerbaymalay.github.io/meshrelay/?relay=http://127.0.0.1:8080#m={message_id}&key={key}&iv={iv}
```

The encryption key stays in the URL fragment (`#`) — browsers never send it to servers. When the Web Reader is hosted on the same origin as your relay reverse proxy, it defaults automatically to `window.location.origin`.

---

## Configuration

| Setting | TOML Key | Env / CLI Override | Default |
| :--- | :--- | :--- | :--- |
| Public Relay URL | `relay_url` | `MESHRELAY_RELAY_URL` / `--relay-url` | `http://127.0.0.1:8080` |
| Listen Host / Port | `host`, `port` | — | `0.0.0.0`, `8080` |
| SQLite Database | `database_path` | — | `messages.db` |
| Peer Relays | `[[known_peers]]` | — | `[]` (empty) |

For a production deployment, terminate TLS via a reverse proxy (Caddy/Nginx), set `relay_url = "https://relay.yourdomain.com"` (or `MESHRELAY_RELAY_URL`), and register trusted peer relays under `[[known_peers]]` in `relay-daemon/config.toml`.

---

## How It Works

### Protocol Flow

```mermaid
sequenceDiagram
    autonumber
    participant Alice as "Alice (App)"
    participant RelayA as "Relay Node A"
    participant RelayB as "Relay Node B (Peer)"
    participant Bob as "Bob (App)"
    participant Carol as "Carol (Web Reader)"

    Bob->>RelayA: "POST /api/v1/register (public key + fingerprint)"
    Alice->>RelayA: "POST /api/v1/messages (ciphertext only)"
    opt "Relay-to-Relay Federation"
        RelayA->>RelayB: "POST /api/v1/relay/forward (ciphertext + source_relay_id)"
    end
    Bob->>RelayA: "GET /api/v1/messages/{recipient_id}"
    RelayA-->>Bob: "Pending ciphertext bundle"
    Bob->>RelayA: "POST /api/v1/messages/{message_id}/ack"
    Note over Alice,Carol: "Non-app recipient receives link with #m=&key=&iv= fragment"
    Carol->>RelayA: "GET /api/v1/messages/{message_id} (key stays in browser)"
    RelayA-->>Carol: "Ciphertext"
    Note right of Carol: "Client-side AES-GCM decrypt via Web Crypto API"
```

```
Alice (app) --encrypted--> Relay --encrypted--> Bob (app)
                              |
                              +--> Local Mesh (BLE / Wi-Fi Direct when offline)
                              |
                              v
                        Carol (no app)
                        opens Web Reader link (#m=...&key=...) → decrypts in browser
```

| Mode | Description |
|------|-------------|
| **Relay** | Encrypted messages stored on volunteer or self-hosted nodes. Recipients retrieve when online. |
| **Web Reader** | Non-users get a secure link via SMS/email. Decrypt in browser, no app needed. |
| **Local Mesh** | Bluetooth/Wi-Fi Direct sync when internet is unavailable. |

---

## Relay API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/v1/register` | Register a public key |
| POST | `/api/v1/messages` | Store encrypted message |
| GET | `/api/v1/messages/{id}` | Fetch pending messages |
| POST | `/api/v1/messages/{id}/ack` | Acknowledge delivery |
| POST | `/api/v1/relay/forward` | Forward between relays |
| GET | `/api/v1/relay/peers` | List configured peer relays |
| GET | `/api/v1/health` | Health check |

---

## Trust Model

- **Relays see only ciphertext** — never plaintext, keys, contacts, or identities.
- **Web reader** does client-side decryption via Web Crypto API.
- **URL fragment** (`#`) is never sent to servers by browsers.

---

## Related Projects

<div align="center">

| Project | Platform | Description | Link |
|---------|----------|-------------|------|
| 🛡️ **Cyph3rChat** | 📱 Android | E2E encrypted messaging (Double Ratchet) | [Source →](https://github.com/earnerbaymalay/cyph3rchat) |
| 🌌 **Aether** | 📱 Android (Termux) | Local-first AI workstation | [Source →](https://github.com/earnerbaymalay/aether) |

</div>

---

## Documentation

- **[📖 Usage Guide](USAGE.md)** — Relay setup, web reader, Raspberry Pi deployment.
- **[🔧 Troubleshooting](TROUBLESHOOTING.md)** — Common relay issues, build fixes.
- **[📜 Changelog](CHANGELOG.md)** — Release history and `v0.1.0` / `v1.0.0` notes.
- **[🗺️ Roadmap](docs/ROADMAP.md)** — Mobile app, SMS gateway, public relay registry.
- **[🔒 Security](docs/SECURITY.md)** — Threat model, encryption details.

---

## License

Licensed under the [Apache License 2.0](LICENSE). You may use, modify and redistribute this project, including commercially, provided you keep the copyright notice and the [NOTICE](NOTICE) file, credit the original project and author (earnerbaymalay), and state any changes you made. The name "MeshRelay" and related branding are not licensed for use as the name of a derivative product.

If you build on MeshRelay, please link to https://github.com/earnerbaymalay/meshrelay in your README or credits screen.
