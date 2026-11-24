//! Personal access tokens for the shared library's HTTP API. Only hashes are stored,
//! in a catalog table that never leaves this library.
use super::*;
use duckdb::{OptionalExt, params};
use sha2::{Digest, Sha256};

const PREFIX: &str = "hst_";

#[derive(Debug, Clone, Serialize)]
pub struct Token {
    pub id: String,
    pub name: String,
    pub created_ms: i64,
    pub revoked_ms: Option<i64>,
}
/// A new token. The secret is shown once and never stored.
#[derive(Debug, Clone, Serialize)]
pub struct IssuedToken {
    #[serde(flatten)]
    pub token: Token,
    pub secret: String,
}

pub(crate) fn hash(secret: &str) -> String {
    format!("{:x}", Sha256::digest(secret.as_bytes()))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

impl Library {
    pub fn create_token(&self, name: &str, c: &Control) -> Result<IssuedToken> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 100 || name.chars().any(char::is_control) {
            return Err(Error::new(
                "invalid_arguments",
                "Token name must be 1–100 characters",
            ));
        }
        let secret = format!("{PREFIX}{}{}", id(), id());
        let token = Token {
            id: id(),
            name: name.into(),
            created_ms: now_ms(),
            revoked_ms: None,
        };
        let _life = self.lifecycle(c)?;
        let _writer = self.writer(c)?;
        let conn = self.connect(false, c)?;
        conn.execute_batch("BEGIN")?;
        conn.execute(
            "INSERT INTO catalog.access_tokens VALUES (?,?,?,?,NULL)",
            params![token.id, token.name, hash(&secret), token.created_ms],
        )?;
        conn.execute_batch("COMMIT")?;
        Ok(IssuedToken { token, secret })
    }

    pub fn tokens(&self, c: &Control) -> Result<Vec<Token>> {
        let conn = self.connect(true, c)?;
        let mut statement = conn.prepare(
            "SELECT id,name,created_ms,revoked_ms FROM catalog.access_tokens ORDER BY created_ms,id",
        )?;
        Ok(statement
            .query_map([], |r| {
                Ok(Token {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    created_ms: r.get(2)?,
                    revoked_ms: r.get(3)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?)
    }

    pub fn revoke_token(&self, token: &str, c: &Control) -> Result<()> {
        let _life = self.lifecycle(c)?;
        let _writer = self.writer(c)?;
        let conn = self.connect(false, c)?;
        conn.execute_batch("BEGIN")?;
        let changed = conn.execute(
            "UPDATE catalog.access_tokens SET revoked_ms=? WHERE id=? AND revoked_ms IS NULL",
            params![now_ms(), token],
        )?;
        if changed != 1 {
            return Err(Error::new(
                "missing_entity",
                "No active token has this ID; list tokens to find it",
            ));
        }
        conn.execute_batch("COMMIT")?;
        Ok(())
    }

    /// The active token with this secret, if any.
    pub fn verify_token(&self, secret: &str, c: &Control) -> Result<Option<Token>> {
        if !secret.starts_with(PREFIX) {
            return Ok(None);
        }
        let conn = self.connect(true, c)?;
        Ok(conn
            .query_row(
                "SELECT id,name,created_ms FROM catalog.access_tokens WHERE token_hash=? AND revoked_ms IS NULL",
                [hash(secret)],
                |r| {
                    Ok(Token {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        created_ms: r.get(2)?,
                        revoked_ms: None,
                    })
                },
            )
            .optional()?)
    }
}
