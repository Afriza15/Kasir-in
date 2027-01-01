//! Berkas .kasirin: "KASIRIN\0" | versi u32 | salt 16 | nonce 24 | XChaCha20-Poly1305(SQLite).
use crate::db::{self, SCHEMA_VERSION};
use crate::error::{err, Res};
use argon2::Argon2;
use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    XChaCha20Poly1305,
};
use rusqlite::{
    backup::{Backup, StepResult},
    Connection, OpenFlags,
};
use std::{fs, path::Path};

const MAGIC: &[u8; 8] = b"KASIRIN\0";
const FORMAT: u32 = 1;
const HEADER: usize = 8 + 4 + 16 + 24;

fn cipher(password: &str, salt: &[u8]) -> Res<XChaCha20Poly1305> {
    let mut key = [0u8; 32];
    if Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .is_err()
    {
        return err("internal: kdf");
    }
    match XChaCha20Poly1305::new_from_slice(&key) {
        Ok(c) => Ok(c),
        Err(_) => err("internal: key"),
    }
}

/// Membuat isi berkas backup. Token akun tersimpan dan PIN tidak ikut disalin.
pub fn create(conn: &Connection, password: &str, work_dir: &Path) -> Res<Vec<u8>> {
    if password.chars().count() < 6 {
        return err("password_short");
    }
    let tmp = work_dir.join("export.tmp.db");
    let _ = fs::remove_file(&tmp);
    let result = (|| -> Res<Vec<u8>> {
        conn.execute("VACUUM INTO ?1", [tmp.to_string_lossy().as_ref()])?;
        {
            let copy = Connection::open(&tmp)?;
            copy.execute_batch("DELETE FROM saved_sessions; UPDATE users SET pin_hash = NULL; VACUUM;")?;
        }
        let plain = fs::read(&tmp)?;
        let mut rnd = [0u8; 40];
        if getrandom::fill(&mut rnd).is_err() {
            return err("internal: rng");
        }
        let (salt, nonce) = rnd.split_at(16);
        let mut out = Vec::with_capacity(HEADER + plain.len() + 16);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&FORMAT.to_le_bytes());
        out.extend_from_slice(&rnd);
        let Ok(nonce) = nonce.try_into() else { return err("internal: nonce") };
        let enc = cipher(password, salt)?.encrypt(nonce, Payload { msg: &plain, aad: &out });
        let Ok(enc) = enc else { return err("internal: encrypt") };
        out.extend_from_slice(&enc);
        Ok(out)
    })();
    let _ = fs::remove_file(&tmp);
    result
}

fn decrypt(data: &[u8], password: &str) -> Res<Vec<u8>> {
    if data.len() <= HEADER || &data[..8] != MAGIC {
        return err("backup_invalid");
    }
    if data[8..12] != FORMAT.to_le_bytes() {
        return err("backup_version");
    }
    let salt = &data[12..28];
    let Ok(nonce) = data[28..HEADER].try_into() else { return err("backup_invalid") };
    let aad = &data[..HEADER];
    match cipher(password, salt)?.decrypt(nonce, Payload { msg: &data[HEADER..], aad }) {
        Ok(p) => Ok(p),
        Err(_) => err("backup_password"),
    }
}

fn validate(path: &Path) -> Res<Connection> {
    let src = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let check: String = src.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    if check != "ok" {
        return err("backup_invalid");
    }
    let version: i64 = src.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version != SCHEMA_VERSION {
        return err("backup_version");
    }
    let tables: i64 = src.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN
         ('users','saved_sessions','units','categories','products','product_categories',
          'transactions','transaction_items','settings')",
        [],
        |r| r.get(0),
    )?;
    if tables != 9 {
        return err("backup_invalid");
    }
    Ok(src)
}

/// Mengganti seluruh data. Bila ada langkah yang gagal, data lama tidak berubah.
pub fn restore(
    live: &mut Connection,
    data: &[u8],
    password: &str,
    work_dir: &Path,
    now: i64,
) -> Res<()> {
    let plain = decrypt(data, password)?;
    let tmp = work_dir.join("import.tmp.db");
    let _ = fs::remove_file(&tmp);
    let result = (|| -> Res<()> {
        fs::write(&tmp, &plain)?;
        let src = validate(&tmp)?;
        // Salinan data lama lebih dulu.
        let safety = work_dir.join(format!("sebelum-pulihkan-{now}.db"));
        let _ = fs::remove_file(&safety);
        live.execute("VACUUM INTO ?1", [safety.to_string_lossy().as_ref()])?;
        {
            let b = Backup::new(&src, live)?;
            // -1 = salin semua halaman dalam satu langkah (atomik).
            if b.step(-1)? != StepResult::Done {
                return err("internal: restore");
            }
        }
        db::init(live)?;
        Ok(())
    })();
    let _ = fs::remove_file(&tmp);
    result
}
