//! Pembayaran dan histori transaksi.
use crate::error::{err, Res};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

const MAX_QTY: i64 = 100_000;

#[derive(Deserialize)]
pub struct CartLine {
    pub product_id: i64,
    pub qty: i64,
}

#[derive(Serialize, Debug)]
pub struct Receipt {
    pub id: i64,
    pub total: i64,
    pub received: i64,
    pub change: i64,
}

#[derive(Serialize, Debug)]
pub struct TrxRow {
    pub id: i64,
    pub created_at: i64,
    pub cashier: String,
    pub method: String,
    pub total: i64,
    pub received: i64,
    pub change: i64,
    pub item_count: i64,
}

#[derive(Serialize, Debug)]
pub struct TrxItem {
    pub name: String,
    pub price: i64,
    pub qty: i64,
}

#[derive(Serialize)]
pub struct TrxPage {
    pub items: Vec<TrxRow>,
    pub total: i64,
}

#[derive(Serialize)]
pub struct TrxDetail {
    pub head: TrxRow,
    pub lines: Vec<TrxItem>,
}

/// Menyimpan transaksi secara atomik. Harga diambil dari database, bukan dari UI.
pub fn checkout(
    conn: &Connection,
    cashier: &str,
    lines: &[CartLine],
    method: &str,
    received: i64,
    expected_total: i64,
    now: i64,
) -> Res<Receipt> {
    if lines.is_empty() {
        return err("cart_empty");
    }
    if method != "cash" && method != "qris" {
        return err("invalid");
    }
    let tx = conn.unchecked_transaction()?;
    let mut total: i64 = 0;
    let mut rows = Vec::with_capacity(lines.len());
    for l in lines {
        if !(1..=MAX_QTY).contains(&l.qty) {
            return err("qty_invalid");
        }
        let p: Option<(String, i64)> = tx
            .query_row(
                "SELECT name, price FROM products WHERE id = ?1",
                [l.product_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((name, price)) = p else {
            return err("cart_changed");
        };
        total = match price.checked_mul(l.qty).and_then(|s| total.checked_add(s)) {
            Some(t) => t,
            None => return err("qty_invalid"),
        };
        rows.push((l.product_id, name, price, l.qty));
    }
    if total != expected_total {
        return err("cart_changed");
    }
    let received = if method == "qris" { total } else { received };
    if received < total {
        return err("money_short");
    }
    let change = received - total;
    tx.execute(
        "INSERT INTO transactions(created_at, cashier, method, total, received, change)
         VALUES(?1,?2,?3,?4,?5,?6)",
        params![now, cashier, method, total, received, change],
    )?;
    let id = tx.last_insert_rowid();
    for (pid, name, price, qty) in rows {
        tx.execute(
            "INSERT INTO transaction_items(transaction_id, product_id, name, price, qty)
             VALUES(?1,?2,?3,?4,?5)",
            params![id, pid, name, price, qty],
        )?;
    }
    tx.commit()?;
    Ok(Receipt { id, total, received, change })
}

#[derive(Deserialize, Default)]
pub struct HistoryFilter {
    /// Detik Unix; batas bawah inklusif, batas atas eksklusif.
    pub from: Option<i64>,
    pub to: Option<i64>,
    pub method: Option<String>,
    /// Nomor transaksi, nama barang, atau nama kasir.
    pub query: Option<String>,
}

const HEAD: &str = "SELECT t.id, t.created_at, t.cashier, t.method, t.total, t.received, t.change,
  (SELECT COALESCE(SUM(qty),0) FROM transaction_items WHERE transaction_id = t.id)
  FROM transactions t";

const COND: &str = "(?1 IS NULL OR t.created_at >= ?1)
  AND (?2 IS NULL OR t.created_at < ?2)
  AND (?3 IS NULL OR t.method = ?3)
  AND (?4 = '' OR CAST(t.id AS TEXT) = ltrim(?4, '#')
       OR instr(lower(t.cashier), lower(?4)) > 0
       OR EXISTS(SELECT 1 FROM transaction_items i
                 WHERE i.transaction_id = t.id AND instr(lower(i.name), lower(?4)) > 0))";

fn map_head(r: &rusqlite::Row) -> rusqlite::Result<TrxRow> {
    Ok(TrxRow {
        id: r.get(0)?,
        created_at: r.get(1)?,
        cashier: r.get(2)?,
        method: r.get(3)?,
        total: r.get(4)?,
        received: r.get(5)?,
        change: r.get(6)?,
        item_count: r.get(7)?,
    })
}

pub fn history(conn: &Connection, f: &HistoryFilter, limit: i64, offset: i64) -> Res<TrxPage> {
    let q = f.query.as_deref().unwrap_or("").trim();
    let total = conn.query_row(
        &format!("SELECT COUNT(*) FROM transactions t WHERE {COND}"),
        params![f.from, f.to, f.method, q],
        |r| r.get(0),
    )?;
    let mut st = conn.prepare(&format!(
        "{HEAD} WHERE {COND} ORDER BY t.created_at DESC, t.id DESC LIMIT ?5 OFFSET ?6"
    ))?;
    let rows = st.query_map(
        params![f.from, f.to, f.method, q, limit.clamp(1, 200), offset.max(0)],
        map_head,
    )?;
    Ok(TrxPage { items: rows.collect::<Result<_, _>>()?, total })
}

pub fn detail(conn: &Connection, id: i64) -> Res<TrxDetail> {
    let head = conn
        .query_row(&format!("{HEAD} WHERE t.id = ?1"), [id], map_head)
        .optional()?;
    let Some(head) = head else {
        return err("not_found");
    };
    let mut st = conn.prepare(
        "SELECT name, price, qty FROM transaction_items WHERE transaction_id = ?1 ORDER BY id",
    )?;
    let lines = st
        .query_map([id], |r| Ok(TrxItem { name: r.get(0)?, price: r.get(1)?, qty: r.get(2)? }))?
        .collect::<Result<_, _>>()?;
    Ok(TrxDetail { head, lines })
}
