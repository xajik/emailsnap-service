//! D1 access. Stores accounts, settings, verified sender addresses, one-time code hashes and daily
//! counters only. No email subject, body, attachment or summary is ever written.

use serde::Deserialize;
use wasm_bindgen::JsValue;
use worker::*;

pub struct Db(pub D1Database);

pub fn s(v: &str) -> JsValue {
    JsValue::from_str(v)
}
pub fn n(v: i64) -> JsValue {
    JsValue::from_f64(v as f64)
}

#[derive(Deserialize)]
struct SettingsRow {
    pattern: String,
    include_summary: i64,
}

#[derive(Deserialize)]
struct CountRow {
    count: i64,
}

#[derive(Deserialize)]
struct UidRow {
    uid: String,
}

#[derive(Deserialize)]
pub struct SenderRow {
    pub email: String,
}

#[derive(Deserialize)]
pub struct CodeRow {
    pub code_hash: String,
    pub expires_at: i64,
    pub attempts: i64,
    pub created_at: i64,
}

pub struct Settings {
    pub pattern: String,
    pub include_summary: bool,
}

impl Db {
    pub fn new(env: &Env) -> Result<Db> {
        Ok(Db(env.d1("DB")?))
    }

    pub async fn ensure_user(&self, uid: &str, now: i64, default_pattern: &str) -> Result<()> {
        let a = self
            .0
            .prepare(
                "INSERT INTO users(uid, created_at) VALUES(?1, ?2) ON CONFLICT(uid) DO NOTHING",
            )
            .bind(&[s(uid), n(now)])?;
        let b = self
            .0
            .prepare("INSERT INTO settings(uid, pattern, include_summary, updated_at) VALUES(?1, ?2, 1, ?3) ON CONFLICT(uid) DO NOTHING")
            .bind(&[s(uid), s(default_pattern), n(now)])?;
        self.0.batch(vec![a, b]).await?;
        Ok(())
    }

    pub async fn settings(&self, uid: &str) -> Result<Option<Settings>> {
        let row = self
            .0
            .prepare("SELECT pattern, include_summary FROM settings WHERE uid = ?1")
            .bind(&[s(uid)])?
            .first::<SettingsRow>(None)
            .await?;
        Ok(row.map(|r| Settings {
            pattern: r.pattern,
            include_summary: r.include_summary != 0,
        }))
    }

    pub async fn put_settings(
        &self,
        uid: &str,
        pattern: &str,
        include_summary: bool,
        now: i64,
    ) -> Result<()> {
        self.0
            .prepare("UPDATE settings SET pattern = ?2, include_summary = ?3, updated_at = ?4 WHERE uid = ?1")
            .bind(&[s(uid), s(pattern), n(include_summary as i64), n(now)])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn senders(&self, uid: &str) -> Result<Vec<SenderRow>> {
        self.0
            .prepare("SELECT email FROM senders WHERE uid = ?1 ORDER BY verified_at")
            .bind(&[s(uid)])?
            .all()
            .await?
            .results()
    }

    pub async fn sender_owner(&self, email: &str) -> Result<Option<String>> {
        Ok(self
            .0
            .prepare("SELECT uid FROM senders WHERE email = ?1")
            .bind(&[s(email)])?
            .first::<UidRow>(None)
            .await?
            .map(|r| r.uid))
    }

    pub async fn code(&self, uid: &str, email: &str) -> Result<Option<CodeRow>> {
        self.0
            .prepare("SELECT code_hash, expires_at, attempts, created_at FROM verify_codes WHERE uid = ?1 AND email = ?2")
            .bind(&[s(uid), s(email)])?
            .first::<CodeRow>(None)
            .await
    }

    pub async fn put_code(
        &self,
        uid: &str,
        email: &str,
        hash: &str,
        now: i64,
        ttl: i64,
    ) -> Result<()> {
        self.0
            .prepare("INSERT OR REPLACE INTO verify_codes(uid, email, code_hash, created_at, expires_at, attempts) VALUES(?1, ?2, ?3, ?4, ?5, 0)")
            .bind(&[s(uid), s(email), s(hash), n(now), n(now + ttl)])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn bump_attempts(&self, uid: &str, email: &str) -> Result<()> {
        self.0
            .prepare(
                "UPDATE verify_codes SET attempts = attempts + 1 WHERE uid = ?1 AND email = ?2",
            )
            .bind(&[s(uid), s(email)])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn purge_codes(&self, now: i64) -> Result<()> {
        self.0
            .prepare("DELETE FROM verify_codes WHERE expires_at < ?1")
            .bind(&[n(now)])?
            .run()
            .await?;
        Ok(())
    }

    /// Atomically move a verified address into `senders`. Fails if another account owns it.
    pub async fn confirm_sender(&self, uid: &str, email: &str, now: i64) -> Result<()> {
        let a = self
            .0
            .prepare("INSERT INTO senders(email, uid, verified_at) VALUES(?1, ?2, ?3)")
            .bind(&[s(email), s(uid), n(now)])?;
        let b = self
            .0
            .prepare("DELETE FROM verify_codes WHERE uid = ?1 AND email = ?2")
            .bind(&[s(uid), s(email)])?;
        self.0.batch(vec![a, b]).await?;
        Ok(())
    }

    pub async fn delete_sender(&self, uid: &str, email: &str) -> Result<()> {
        self.0
            .prepare("DELETE FROM senders WHERE uid = ?1 AND email = ?2")
            .bind(&[s(uid), s(email)])?
            .run()
            .await?;
        Ok(())
    }

    /// Increment a daily counter and return the new value.
    pub async fn bump_usage(&self, uid: &str, key: &str) -> Result<i64> {
        let row = self
            .0
            .prepare("INSERT INTO usage(uid, day, count) VALUES(?1, ?2, 1) ON CONFLICT(uid, day) DO UPDATE SET count = count + 1 RETURNING count")
            .bind(&[s(uid), s(key)])?
            .first::<CountRow>(None)
            .await?;
        Ok(row.map(|r| r.count).unwrap_or(i64::MAX))
    }

    /// Current value of a counter without incrementing it.
    pub async fn usage(&self, uid: &str, key: &str) -> Result<i64> {
        let row = self
            .0
            .prepare("SELECT count FROM usage WHERE uid = ?1 AND day = ?2")
            .bind(&[s(uid), s(key)])?
            .first::<CountRow>(None)
            .await?;
        Ok(row.map(|r| r.count).unwrap_or(0))
    }

    pub async fn delete_user(&self, uid: &str) -> Result<()> {
        let stmts = ["verify_codes", "senders", "settings", "usage", "users"]
            .iter()
            .map(|t| {
                self.0
                    .prepare(format!("DELETE FROM {t} WHERE uid = ?1"))
                    .bind(&[s(uid)])
            })
            .collect::<Result<Vec<_>>>()?;
        self.0.batch(stmts).await?;
        Ok(())
    }
}
