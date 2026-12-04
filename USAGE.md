# MeshRelay usage guide

Instructions for setting up and using MeshRelay.

---

## Quick start

### Run a relay

1.  Navigate to the `relay-daemon` directory:
    ```bash
    cd relay-daemon
    ```

2.  Copy the example configuration (optional — `meshrelay-daemon` falls back to local-first defaults if `config.toml` is absent):
    ```bash
    cp config.example.toml config.toml
    ```

3.  Run the relay server:
    ```bash
    cargo run --release
    ```

    The relay listens on `0.0.0.0:8080`, advertises `http://127.0.0.1:8080` by default, and uses a SQLite database (`messages.db`) for ciphertext storage.

4.  Override the public relay URL for production / reverse-proxied deployments using either `MESHRELAY_RELAY_URL` or `--relay-url`:
    ```bash
    MESHRELAY_RELAY_URL="https://relay.yourdomain.com" cargo run --release
    # or:
    cargo run --release -- --relay-url https://relay.yourdomain.com
    ```

### Store a message

To store an encrypted message on the relay:

```bash
curl -X POST http://127.0.0.1:8080/api/v1/messages \
  -H "Content-Type: application/json" \
  -d '{
    "recipient_id": "user-uuid",
    "sender_id": "sender-uuid",
    "ciphertext": "base64-encrypted-data",
    "sender_ratchet_key": "hex-encoded-ratchet-key",
    "msg_num": 1
  }'
```

### Fetch messages

To retrieve pending messages for a recipient:

```bash
curl http://127.0.0.1:8080/api/v1/messages/{recipient_id}
```

### Web reader

Non-users can access messages via the hosted [Web Reader](https://earnerbaymalay.github.io/meshrelay) or a self-hosted copy of `web-reader/index.html`:

```
https://earnerbaymalay.github.io/meshrelay/?relay=http://127.0.0.1:8080#m={message_id}&key={encryption_key}&iv={iv}
```

- Replace `?relay=` with your custom production relay URL (for example `?relay=https://relay.yourdomain.com`), or type it directly into the **Relay Server URL** bar in the page.
- When `web-reader/index.html` is served from the same origin as your relay reverse proxy, it automatically uses `window.location.origin`.
- The encryption key is embedded in the URL fragment (after `#`), which browsers never send to servers.

---

## Run a relay on Raspberry Pi

1.  Install build tools and Rust:
    ```bash
    sudo apt install build-essential pkg-config libssl-dev
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    source ~/.cargo/env
    ```

2.  Clone the repository and build the relay:
    ```bash
    git clone https://github.com/earnerbaymalay/meshrelay.git
    cd meshrelay/relay-daemon
    cargo build --release
    cp config.example.toml config.toml
    ```

3.  Set up as a systemd service:
    ```bash
    sudo cp meshrelay.service /etc/systemd/system/
    sudo systemctl enable meshrelay
    sudo systemctl start meshrelay
    ```

    A single Raspberry Pi 4 can support approximately 1,000 users and 10,000 messages daily.

---

## Troubleshooting

See `TROUBLESHOOTING.md` for common issues and solutions.

---

[Apache License 2.0](LICENSE)
