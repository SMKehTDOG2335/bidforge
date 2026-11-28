//! Password and session primitives for the small, same-origin MVP.

use base64::Engine;
use ring::{
    digest::{SHA256, digest},
    pbkdf2::{self, PBKDF2_HMAC_SHA256},
    rand::{SecureRandom, SystemRandom},
};
use rusqlite::{Connection, OptionalExtension, params};
use std::num::NonZeroU32;

const PASSWORD_ITERATIONS: u32 = 210_000;
const PASSWORD_BYTES: usize = 32;
const SESSION_SECONDS: i64 = 60 * 60 * 24 * 14;

#[derive(Clone, Debug)]
pub struct Account {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub company_name: String,
    pub role: String,
    pub vendor_id: Option<String>,
}

pub struct Credentials {
    pub account: Account,
    pub salt: Vec<u8>,
    pub password_hash: Vec<u8>,
}

pub fn random_token() -> Result<String, &'static str> {
    let mut bytes = [0_u8; 32];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| "Secure random source unavailable")?;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes))
}

pub fn password_digest(password: &[u8]) -> Result<([u8; 16], [u8; PASSWORD_BYTES]), &'static str> {
    let mut salt = [0_u8; 16];
    SystemRandom::new()
        .fill(&mut salt)
        .map_err(|_| "Secure random source unavailable")?;
    let mut output = [0_u8; PASSWORD_BYTES];
    pbkdf2::derive(
        PBKDF2_HMAC_SHA256,
        NonZeroU32::new(PASSWORD_ITERATIONS).ok_or("Invalid password hash configuration")?,
        &salt,
        password,
        &mut output,
    );
    Ok((salt, output))
}

pub fn verify_password(password: &[u8], salt: &[u8], expected: &[u8]) -> bool {
    let Some(iterations) = NonZeroU32::new(PASSWORD_ITERATIONS) else {
        return false;
    };
    pbkdf2::verify(PBKDF2_HMAC_SHA256, iterations, salt, password, expected).is_ok()
}

fn session_hash(token: &str) -> Vec<u8> {
    digest(&SHA256, token.as_bytes()).as_ref().to_vec()
}

pub fn create_session(
    connection: &Connection,
    account_id: &str,
    token: &str,
    now: i64,
) -> rusqlite::Result<()> {
    connection.execute("DELETE FROM sessions WHERE expires_at <= ?1", [now])?;
    connection.execute(
        "INSERT INTO sessions(token_hash,account_id,expires_at,created_at) VALUES (?1,?2,?3,?4)",
        params![session_hash(token), account_id, now + SESSION_SECONDS, now],
    )?;
    Ok(())
}

pub fn account_for_session(
    connection: &Connection,
    token: &str,
    now: i64,
) -> rusqlite::Result<Option<Account>> {
    connection
        .query_row(
            "SELECT a.id,a.email,a.display_name,a.company_name,a.role,v.id
             FROM sessions s JOIN accounts a ON a.id=s.account_id
             LEFT JOIN vendors v ON v.account_id=a.id
             WHERE s.token_hash=?1 AND s.expires_at>?2",
            params![session_hash(token), now],
            |row| {
                Ok(Account {
                    id: row.get(0)?,
                    email: row.get(1)?,
                    display_name: row.get(2)?,
                    company_name: row.get(3)?,
                    role: row.get(4)?,
                    vendor_id: row.get(5)?,
                })
            },
        )
        .optional()
}

pub fn delete_session(connection: &Connection, token: &str) -> rusqlite::Result<()> {
    connection.execute(
        "DELETE FROM sessions WHERE token_hash=?1",
        [session_hash(token)],
    )?;
    Ok(())
}

pub fn account_credentials(
    connection: &Connection,
    email: &str,
) -> rusqlite::Result<Option<Credentials>> {
    connection
        .query_row(
            "SELECT a.id,a.email,a.display_name,a.company_name,a.role,a.password_salt,a.password_hash,v.id
             FROM accounts a LEFT JOIN vendors v ON v.account_id=a.id WHERE a.email=?1",
            [email],
            |row| {
                Ok(Credentials {
                    account: Account {
                        id: row.get(0)?,
                        email: row.get(1)?,
                        display_name: row.get(2)?,
                        company_name: row.get(3)?,
                        role: row.get(4)?,
                        vendor_id: row.get(7)?,
                    },
                    salt: row.get(5)?,
                    password_hash: row.get(6)?,
                })
            },
        )
        .optional()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_digests_are_salted_and_verify_only_the_original_password() {
        let (salt, digest) = password_digest(b"long example password").unwrap();
        assert!(verify_password(b"long example password", &salt, &digest));
        assert!(!verify_password(b"different password", &salt, &digest));
        let (another_salt, another_digest) = password_digest(b"long example password").unwrap();
        assert_ne!(salt, another_salt);
        assert_ne!(digest, another_digest);
    }

    #[test]
    fn session_tokens_are_random_and_session_lookup_expires() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(
            "CREATE TABLE accounts(id TEXT PRIMARY KEY,email TEXT,display_name TEXT,company_name TEXT,role TEXT,password_salt BLOB,password_hash BLOB);
             CREATE TABLE vendors(id TEXT PRIMARY KEY,account_id TEXT);
             CREATE TABLE sessions(token_hash BLOB PRIMARY KEY,account_id TEXT,expires_at INTEGER,created_at INTEGER);
             INSERT INTO accounts VALUES('a1','a@example.test','A','Acme','buyer',X'00',X'00');",
        ).unwrap();
        let first = random_token().unwrap();
        let second = random_token().unwrap();
        assert_ne!(first, second);
        create_session(&connection, "a1", &first, 100).unwrap();
        assert_eq!(
            account_for_session(&connection, &first, 100)
                .unwrap()
                .unwrap()
                .id,
            "a1"
        );
        assert!(
            account_for_session(&connection, &first, 100 + SESSION_SECONDS)
                .unwrap()
                .is_none()
        );
    }
}
