use serde::Deserialize;
use std::time::Instant;

const DEFAULT_RELAY_URL: &str = "http://127.0.0.1:8080";

fn default_relay_url() -> String {
    DEFAULT_RELAY_URL.to_string()
}

fn default_known_peers() -> Vec<PeerConfig> {
    Vec::new()
}

#[derive(Deserialize)]
pub struct RelayConfig {
    pub relay_id: String,
    pub host: String,
    pub port: u16,
    #[serde(default = "default_relay_url")]
    pub relay_url: String,
    pub database_path: String,
    pub max_message_size: usize,
    pub max_messages_per_user: usize,
    pub cleanup_interval_minutes: u64,
    #[serde(default = "default_known_peers")]
    pub known_peers: Vec<PeerConfig>,
    #[serde(skip, default = "Instant::now")]
    pub start_time: Instant,
}

impl Clone for RelayConfig {
    fn clone(&self) -> Self {
        Self {
            relay_id: self.relay_id.clone(),
            host: self.host.clone(),
            port: self.port,
            relay_url: self.relay_url.clone(),
            database_path: self.database_path.clone(),
            max_message_size: self.max_message_size,
            max_messages_per_user: self.max_messages_per_user,
            cleanup_interval_minutes: self.cleanup_interval_minutes,
            known_peers: self.known_peers.clone(),
            start_time: Instant::now(), // reset on clone
        }
    }
}

#[derive(Deserialize, Clone)]
pub struct PeerConfig {
    pub id: String,
    pub url: String,
    // Reserved for signed relay-to-relay forwarding verification.
    #[allow(dead_code)]
    pub public_key: String,
}

impl RelayConfig {
    pub fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let contents = std::fs::read_to_string(path)?;
        let mut config: RelayConfig = toml::from_str(&contents)?;
        config.start_time = Instant::now();
        config.apply_env_overrides();
        Ok(config)
    }

    pub fn apply_env_overrides(&mut self) {
        if let Ok(url) = std::env::var("MESHRELAY_RELAY_URL") {
            self.apply_relay_url_override(&url);
        }
    }

    pub fn apply_relay_url_override(&mut self, url: &str) {
        let trimmed = url.trim().trim_end_matches('/');
        if !trimmed.is_empty() {
            self.relay_url = trimmed.to_string();
        }
    }

    pub fn is_known_peer(&self, relay_id: &str) -> bool {
        self.known_peers.iter().any(|p| p.id == relay_id)
    }
}

impl Default for RelayConfig {
    fn default() -> Self {
        Self {
            relay_id: format!("relay_{}", uuid::Uuid::new_v4().simple()),
            host: "0.0.0.0".into(),
            port: 8080,
            relay_url: default_relay_url(),
            database_path: "messages.db".into(),
            max_message_size: 65536, // 64KB max ciphertext
            max_messages_per_user: 1000,
            cleanup_interval_minutes: 60,
            known_peers: vec![],
            start_time: Instant::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_uses_local_relay_url() {
        let cfg = RelayConfig::default();
        assert_eq!(cfg.relay_url, "http://127.0.0.1:8080");
        assert_eq!(cfg.port, 8080);
    }

    #[test]
    fn parses_toml_without_relay_url_or_peers() {
        let raw = r#"
relay_id = "test_relay"
host = "127.0.0.1"
port = 9090
database_path = "test.db"
max_message_size = 1024
max_messages_per_user = 10
cleanup_interval_minutes = 5
"#;
        let cfg: RelayConfig = toml::from_str(raw).expect("valid toml");
        assert_eq!(cfg.relay_url, "http://127.0.0.1:8080");
        assert!(cfg.known_peers.is_empty());
    }

    #[test]
    fn apply_relay_url_override_trims_trailing_slash() {
        let mut cfg = RelayConfig::default();
        cfg.apply_relay_url_override("  https://relay.yourdomain.com/  ");
        assert_eq!(cfg.relay_url, "https://relay.yourdomain.com");

        cfg.apply_relay_url_override("   ");
        assert_eq!(cfg.relay_url, "https://relay.yourdomain.com");
    }

    #[test]
    fn is_known_peer_matches_configured_ids() {
        let mut cfg = RelayConfig::default();
        cfg.known_peers.push(PeerConfig {
            id: "peer_one".into(),
            url: "http://127.0.0.1:8081".into(),
            public_key: "abc".into(),
        });
        assert!(cfg.is_known_peer("peer_one"));
        assert!(!cfg.is_known_peer("unknown"));
    }
}
