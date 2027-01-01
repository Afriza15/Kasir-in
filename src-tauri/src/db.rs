use crate::error::Res;
use rusqlite::{Connection, OptionalExtension};
use std::path::Path;

pub const SCHEMA_VERSION: i64 = 1;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS users(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  username TEXT NOT NULL UNIQUE COLLATE NOCASE,
  role TEXT NOT NULL CHECK(role IN ('admin','seller')),
  pass_hash TEXT NOT NULL,
  pin_hash TEXT);
CREATE TABLE IF NOT EXISTS saved_sessions(
  token_hash TEXT PRIMARY KEY,
  user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  pin_fails INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS units(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE);
CREATE TABLE IF NOT EXISTS categories(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE);
CREATE TABLE IF NOT EXISTS products(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  barcode TEXT UNIQUE,
  price INTEGER NOT NULL CHECK(price >= 0),
  unit_id INTEGER NOT NULL REFERENCES units(id));
CREATE INDEX IF NOT EXISTS idx_products_name ON products(name COLLATE NOCASE);
CREATE TABLE IF NOT EXISTS product_categories(
  product_id INTEGER NOT NULL REFERENCES products(id) ON DELETE CASCADE,
  category_id INTEGER NOT NULL REFERENCES categories(id),
  PRIMARY KEY(product_id, category_id));
CREATE INDEX IF NOT EXISTS idx_pc_category ON product_categories(category_id);
-- Batas 3 kategori juga dijaga oleh database.
CREATE TRIGGER IF NOT EXISTS trg_max_categories BEFORE INSERT ON product_categories
WHEN (SELECT COUNT(*) FROM product_categories WHERE product_id = NEW.product_id) >= 3
BEGIN SELECT RAISE(ABORT, 'max_categories'); END;
CREATE TABLE IF NOT EXISTS transactions(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  created_at INTEGER NOT NULL,
  cashier TEXT NOT NULL,
  method TEXT NOT NULL CHECK(method IN ('cash','qris')),
  total INTEGER NOT NULL,
  received INTEGER NOT NULL,
  change INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS idx_trx_date ON transactions(created_at);
-- Nama dan harga disalin; product_id sengaja tanpa foreign key.
CREATE TABLE IF NOT EXISTS transaction_items(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  transaction_id INTEGER NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
  product_id INTEGER,
  name TEXT NOT NULL,
  price INTEGER NOT NULL,
  qty INTEGER NOT NULL CHECK(qty > 0));
CREATE INDEX IF NOT EXISTS idx_items_trx ON transaction_items(transaction_id);
CREATE TABLE IF NOT EXISTS settings(key TEXT PRIMARY KEY, value TEXT NOT NULL);
";

pub fn open(path: &Path) -> Res<Connection> {
    let conn = Connection::open(path)?;
    init(&conn)?;
    Ok(conn)
}

pub fn init(conn: &Connection) -> Res<()> {
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version == 0 {
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(SCHEMA)?;
        for u in ["Pcs", "Bungkus", "Keteng", "Renceng"] {
            tx.execute("INSERT OR IGNORE INTO units(name) VALUES(?1)", [u])?;
        }
        for c in ["Makanan", "Minuman"] {
            tx.execute("INSERT OR IGNORE INTO categories(name) VALUES(?1)", [c])?;
        }
        tx.execute_batch(&format!("PRAGMA user_version = {SCHEMA_VERSION};"))?;
        tx.commit()?;
    }
    Ok(())
}

pub fn get_setting(conn: &Connection, key: &str) -> Res<Option<String>> {
    Ok(conn
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0))
        .optional()?)
}

pub fn set_setting(conn: &Connection, key: &str, value: &str) -> Res<()> {
    conn.execute(
        "INSERT INTO settings(key, value) VALUES(?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [key, value],
    )?;
    Ok(())
}
