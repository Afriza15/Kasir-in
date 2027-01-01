//! Akun, login, sesi tersimpan, dan pemeriksaan hak akses.
use crate::error::{err, Res};
use argon2::{
    password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier},
    Argon2,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use sha2::{Digest, Sha256};

const MAX_PIN_FAILS: i64 = 5;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub role: String,
}

#[derive(Debug, Serialize)]
pub struct Login {
    pub user: User,
    /// Hanya diisi bila pengguna memilih "Simpan akun".
    pub token: Option<String>,
}

pub fn hash_secret(secret: &str) -> Res<String> {
    match Argon2::default().hash_password(secret.as_bytes()) {
        Ok(h) => Ok(h.to_string()),
        Err(_) => err("internal: hash"),
    }
}

fn verify_secret(secret: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|h| Argon2::default().verify_password(secret.as_bytes(), &h).is_ok())
        .unwrap_or(false)
}

fn token_hash(token: &str) -> String {
    Sha256::digest(token.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

fn new_token() -> Res<String> {
    let mut b = [0u8; 32];
    if getrandom::fill(&mut b).is_err() {
        return err("internal: rng");
    }
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

pub fn has_users(conn: &Connection) -> Res<bool> {
    Ok(conn.query_row("SELECT EXISTS(SELECT 1 FROM users)", [], |r| r.get(0))?)
}

fn check_username(name: &str) -> Res<&str> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return err("username_invalid");
    }
    Ok(name)
}

fn check_password(p: &str) -> Res<()> {
    if p.chars().count() < 6 {
        return err("password_short");
    }
    Ok(())
}

fn check_pin(pin: &str) -> Res<()> {
    if !(4..=8).contains(&pin.len()) || !pin.bytes().all(|b| b.is_ascii_digit()) {
        return err("pin_invalid");
    }
    Ok(())
}

fn insert_user(conn: &Connection, username: &str, password: &str, role: &str) -> Res<User> {
    let username = check_username(username)?;
    check_password(password)?;
    let exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM users WHERE username = ?1)",
        [username],
        |r| r.get(0),
    )?;
    if exists {
        return err("username_taken");
    }
    conn.execute(
        "INSERT INTO users(username, role, pass_hash) VALUES(?1, ?2, ?3)",
        params![username, role, hash_secret(password)?],
    )?;
    Ok(User { id: conn.last_insert_rowid(), username: username.into(), role: role.into() })
}

/// Hanya bisa dipakai saat belum ada akun sama sekali.
pub fn create_first_admin(conn: &Connection, username: &str, password: &str) -> Res<User> {
    if has_users(conn)? {
        return err("forbidden");
    }
    insert_user(conn, username, password, "admin")
}

pub fn create_seller(conn: &Connection, username: &str, password: &str) -> Res<User> {
    insert_user(conn, username, password, "seller")
}

pub fn list_sellers(conn: &Connection) -> Res<Vec<User>> {
    let mut st = conn.prepare(
        "SELECT id, username, role FROM users WHERE role = 'seller' ORDER BY username",
    )?;
    let rows = st.query_map([], |r| {
        Ok(User { id: r.get(0)?, username: r.get(1)?, role: r.get(2)? })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn reset_seller_password(conn: &Connection, id: i64, password: &str) -> Res<()> {
    check_password(password)?;
    let n = conn.execute(
        "UPDATE users SET pass_hash = ?1 WHERE id = ?2 AND role = 'seller'",
        params![hash_secret(password)?, id],
    )?;
    if n == 0 {
        return err("not_found");
    }
    conn.execute("DELETE FROM saved_sessions WHERE user_id = ?1", [id])?;
    Ok(())
}

pub fn delete_seller(conn: &Connection, id: i64) -> Res<()> {
    let n = conn.execute("DELETE FROM users WHERE id = ?1 AND role = 'seller'", [id])?;
    if n == 0 {
        return err("not_found");
    }
    Ok(())
}

pub fn find_user(conn: &Connection, id: i64) -> Res<Option<User>> {
    Ok(conn
        .query_row("SELECT id, username, role FROM users WHERE id = ?1", [id], |r| {
            Ok(User { id: r.get(0)?, username: r.get(1)?, role: r.get(2)? })
        })
        .optional()?)
}

pub fn login(
    conn: &Connection,
    username: &str,
    password: &str,
    save: bool,
    pin: Option<&str>,
) -> Res<Login> {
    let row: Option<(i64, String, String, String)> = conn
        .query_row(
            "SELECT id, username, role, pass_hash FROM users WHERE username = ?1",
            [username.trim()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((id, username, role, hash)) = row else {
        return err("login_failed");
    };
    if !verify_secret(password, &hash) {
        return err("login_failed");
    }
    let token = if save {
        if role == "admin" {
            let pin = pin.unwrap_or("");
            check_pin(pin)?;
            conn.execute(
                "UPDATE users SET pin_hash = ?1 WHERE id = ?2",
                params![hash_secret(pin)?, id],
            )?;
        }
        let token = new_token()?;
        conn.execute(
            "INSERT INTO saved_sessions(token_hash, user_id) VALUES(?1, ?2)",
            params![token_hash(&token), id],
        )?;
        Some(token)
    } else {
        None
    };
    Ok(Login { user: User { id, username, role }, token })
}

/// Masuk dengan akun tersimpan. Admin tetap wajib memasukkan PIN.
pub fn login_saved(conn: &Connection, token: &str, pin: Option<&str>) -> Res<User> {
    let th = token_hash(token);
    let row: Option<(i64, String, String, Option<String>)> = conn
        .query_row(
            "SELECT u.id, u.username, u.role, u.pin_hash FROM saved_sessions s
             JOIN users u ON u.id = s.user_id WHERE s.token_hash = ?1",
            [&th],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((id, username, role, pin_hash)) = row else {
        return err("session_expired");
    };
    if role == "admin" {
        let ok = match (pin, pin_hash) {
            (Some(p), Some(h)) => verify_secret(p, &h),
            _ => false,
        };
        if !ok {
            conn.execute(
                "UPDATE saved_sessions SET pin_fails = pin_fails + 1 WHERE token_hash = ?1",
                [&th],
            )?;
            let removed = conn.execute(
                "DELETE FROM saved_sessions WHERE token_hash = ?1 AND pin_fails >= ?2",
                params![th, MAX_PIN_FAILS],
            )?;
            return err(if removed > 0 { "session_expired" } else { "pin_wrong" });
        }
        conn.execute("UPDATE saved_sessions SET pin_fails = 0 WHERE token_hash = ?1", [&th])?;
    }
    Ok(User { id, username, role })
}

pub fn forget_saved(conn: &Connection, token: &str) -> Res<()> {
    conn.execute("DELETE FROM saved_sessions WHERE token_hash = ?1", [token_hash(token)])?;
    Ok(())
}
