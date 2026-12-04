use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePool},
    Row,
};
use std::str::FromStr;

use crate::models::*;

/// Parameters for storing a new encrypted message.
pub struct NewMessage<'a> {
    pub message_id: &'a str,
    pub recipient_id: &'a str,
    pub sender_id: &'a str,
    pub ciphertext: &'a str,
    pub sender_ratchet_key: &'a str,
    pub msg_num: i64,
    pub ttl_hours: i64,
}

/// Initialize SQLite connection pool
pub async fn init_pool(db_path: &str) -> Result<SqlitePool, sqlx::Error> {
    if db_path == ":memory:" || db_path == "sqlite::memory:" {
        return SqlitePool::connect("sqlite::memory:").await;
    }

    let url = if db_path.starts_with("sqlite:") {
        db_path.to_string()
    } else {
        format!("sqlite:{}", db_path)
    };
    let options = SqliteConnectOptions::from_str(&url)?.create_if_missing(true);
    SqlitePool::connect_with(options).await
}

/// Run database migrations
pub async fn migrate(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            recipient_id TEXT PRIMARY KEY,
            public_key TEXT NOT NULL,
            fingerprint TEXT NOT NULL,
            alias TEXT,
            registered_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS messages (
            message_id TEXT PRIMARY KEY,
            recipient_id TEXT NOT NULL,
            sender_id TEXT NOT NULL,
            ciphertext TEXT NOT NULL,
            sender_ratchet_key TEXT NOT NULL,
            msg_num INTEGER NOT NULL,
            stored_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            expires_at DATETIME NOT NULL,
            delivered INTEGER DEFAULT 0,
            FOREIGN KEY (recipient_id) REFERENCES users(recipient_id)
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_messages_recipient
        ON messages(recipient_id, delivered);
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_messages_expires
        ON messages(expires_at);
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}

/// Register a new user's public key
pub async fn register_user(
    pool: &SqlitePool,
    recipient_id: &str,
    public_key: &str,
    fingerprint: &str,
    alias: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO users (recipient_id, public_key, fingerprint, alias)
        VALUES (?, ?, ?, ?)
        "#,
    )
    .bind(recipient_id)
    .bind(public_key)
    .bind(fingerprint)
    .bind(alias)
    .execute(pool)
    .await?;

    Ok(())
}

/// Get user info by recipient_id
pub async fn get_user(pool: &SqlitePool, recipient_id: &str) -> Result<Option<User>, sqlx::Error> {
    let row = sqlx::query(
        r#"
        SELECT recipient_id, public_key, fingerprint, alias, registered_at
        FROM users WHERE recipient_id = ?
        "#,
    )
    .bind(recipient_id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| User {
        recipient_id: r.get("recipient_id"),
        public_key: r.get("public_key"),
        fingerprint: r.get("fingerprint"),
        alias: r.get("alias"),
        registered_at: r.get("registered_at"),
    }))
}

/// Store an encrypted message
pub async fn store_message(pool: &SqlitePool, msg: NewMessage<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO messages (message_id, recipient_id, sender_id, ciphertext,
                            sender_ratchet_key, msg_num, expires_at)
        VALUES (?, ?, ?, ?, ?, ?, datetime('now', ? || ' hours'))
        "#,
    )
    .bind(msg.message_id)
    .bind(msg.recipient_id)
    .bind(msg.sender_id)
    .bind(msg.ciphertext)
    .bind(msg.sender_ratchet_key)
    .bind(msg.msg_num)
    .bind(msg.ttl_hours)
    .execute(pool)
    .await?;

    Ok(())
}

/// Get all pending (undelivered) messages for a recipient
pub async fn get_pending_messages(
    pool: &SqlitePool,
    recipient_id: &str,
) -> Result<Vec<PendingMessage>, sqlx::Error> {
    let rows = sqlx::query(
        r#"
        SELECT message_id, sender_id, ciphertext, sender_ratchet_key,
               msg_num, stored_at, expires_at, delivered
        FROM messages
        WHERE recipient_id = ? AND delivered = 0
          AND expires_at > datetime('now')
        ORDER BY stored_at ASC
        "#,
    )
    .bind(recipient_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| PendingMessage {
            message_id: r.get("message_id"),
            sender_id: r.get("sender_id"),
            ciphertext: r.get("ciphertext"),
            sender_ratchet_key: r.get("sender_ratchet_key"),
            msg_num: r.get("msg_num"),
            stored_at: r.get("stored_at"),
            expires_at: r.get("expires_at"),
            delivered: r.get::<bool, _>("delivered"),
        })
        .collect())
}

/// Mark a message as delivered
pub async fn acknowledge_message(pool: &SqlitePool, message_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        UPDATE messages SET delivered = 1 WHERE message_id = ?
        "#,
    )
    .bind(message_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Delete expired messages (cleanup job)
pub async fn cleanup_expired(pool: &SqlitePool) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM messages WHERE expires_at <= datetime('now')
        "#,
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

/// Count all messages
pub async fn count_all_messages(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let row = sqlx::query("SELECT COUNT(*) as count FROM messages")
        .fetch_one(pool)
        .await?;
    Ok(row.get("count"))
}

/// Count all registered users
pub async fn count_all_users(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let row = sqlx::query("SELECT COUNT(*) as count FROM users")
        .fetch_one(pool)
        .await?;
    Ok(row.get("count"))
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn setup_db() -> SqlitePool {
        let pool = init_pool(":memory:").await.expect("in-memory sqlite");
        migrate(&pool).await.expect("migrate");
        pool
    }

    #[tokio::test]
    async fn register_store_fetch_ack_and_cleanup() {
        let pool = setup_db().await;

        register_user(
            &pool,
            "user-1",
            "0123456789abcdef0123456789abcdef",
            "fp-1",
            Some("Alice"),
        )
        .await
        .expect("register user");

        let user = get_user(&pool, "user-1")
            .await
            .expect("query user")
            .expect("user exists");
        assert_eq!(user.recipient_id, "user-1");
        assert_eq!(user.alias.as_deref(), Some("Alice"));
        assert_eq!(count_all_users(&pool).await.unwrap(), 1);

        store_message(
            &pool,
            NewMessage {
                message_id: "msg-1",
                recipient_id: "user-1",
                sender_id: "sender-1",
                ciphertext: "Y2lwaGVydGV4dA==",
                sender_ratchet_key: "deadbeef",
                msg_num: 1,
                ttl_hours: 24,
            },
        )
        .await
        .expect("store live message");

        store_message(
            &pool,
            NewMessage {
                message_id: "msg-expired",
                recipient_id: "user-1",
                sender_id: "sender-1",
                ciphertext: "ZXhwaXJlZA==",
                sender_ratchet_key: "deadbeef",
                msg_num: 2,
                ttl_hours: -1,
            },
        )
        .await
        .expect("store expired message");

        assert_eq!(count_all_messages(&pool).await.unwrap(), 2);

        let pending = get_pending_messages(&pool, "user-1").await.unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].message_id, "msg-1");

        acknowledge_message(&pool, "msg-1").await.unwrap();
        let pending_after_ack = get_pending_messages(&pool, "user-1").await.unwrap();
        assert!(pending_after_ack.is_empty());

        let removed = cleanup_expired(&pool).await.unwrap();
        assert_eq!(removed, 1);
        assert_eq!(count_all_messages(&pool).await.unwrap(), 1);
    }
}
