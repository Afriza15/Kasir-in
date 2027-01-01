//! Barang, kategori, dan jenis barang.
use crate::error::{err, Res};
use rusqlite::{params, params_from_iter, types::Value, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

const MAX_PRICE: i64 = 1_000_000_000_000;

#[derive(Serialize, Debug)]
pub struct Named {
    pub id: i64,
    pub name: String,
}

#[derive(Serialize, Debug)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub barcode: Option<String>,
    pub price: i64,
    pub unit_id: i64,
    pub unit: String,
    pub category_ids: Vec<i64>,
}

#[derive(Deserialize)]
pub struct ProductInput {
    pub id: Option<i64>,
    pub name: String,
    pub barcode: Option<String>,
    pub price: i64,
    pub unit_id: i64,
    pub category_ids: Vec<i64>,
}

#[derive(Serialize)]
pub struct Page {
    pub items: Vec<Product>,
    pub total: i64,
}

#[derive(Clone, Copy)]
pub enum Kind {
    Category,
    Unit,
}

impl Kind {
    pub fn parse(s: &str) -> Res<Kind> {
        match s {
            "category" => Ok(Kind::Category),
            "unit" => Ok(Kind::Unit),
            _ => err("invalid"),
        }
    }
    fn table(self) -> &'static str {
        match self {
            Kind::Category => "categories",
            Kind::Unit => "units",
        }
    }
}

pub fn list_named(conn: &Connection, kind: Kind) -> Res<Vec<Named>> {
    let mut st = conn.prepare(&format!("SELECT id, name FROM {} ORDER BY id", kind.table()))?;
    let rows = st.query_map([], |r| Ok(Named { id: r.get(0)?, name: r.get(1)? }))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn add_named(conn: &Connection, kind: Kind, name: &str) -> Res<i64> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 30 {
        return err("name_invalid");
    }
    let n = conn.execute(
        &format!("INSERT OR IGNORE INTO {}(name) VALUES(?1)", kind.table()),
        [name],
    )?;
    if n == 0 {
        return err("name_taken");
    }
    Ok(conn.last_insert_rowid())
}

pub fn delete_named(conn: &Connection, kind: Kind, id: i64) -> Res<()> {
    let used_sql = match kind {
        Kind::Category => "SELECT EXISTS(SELECT 1 FROM product_categories WHERE category_id = ?1)",
        Kind::Unit => "SELECT EXISTS(SELECT 1 FROM products WHERE unit_id = ?1)",
    };
    let used: bool = conn.query_row(used_sql, [id], |r| r.get(0))?;
    if used {
        return err("in_use");
    }
    conn.execute(&format!("DELETE FROM {} WHERE id = ?1", kind.table()), [id])?;
    Ok(())
}

const SELECT: &str = "SELECT p.id, p.name, p.barcode, p.price, p.unit_id, u.name,
  (SELECT group_concat(category_id) FROM product_categories WHERE product_id = p.id)
  FROM products p JOIN units u ON u.id = p.unit_id";

fn map_product(r: &rusqlite::Row) -> rusqlite::Result<Product> {
    let cats: Option<String> = r.get(6)?;
    Ok(Product {
        id: r.get(0)?,
        name: r.get(1)?,
        barcode: r.get(2)?,
        price: r.get(3)?,
        unit_id: r.get(4)?,
        unit: r.get(5)?,
        category_ids: cats
            .unwrap_or_default()
            .split(',')
            .filter_map(|x| x.parse().ok())
            .collect(),
    })
}

pub fn search(
    conn: &Connection,
    query: &str,
    category: Option<i64>,
    limit: i64,
    offset: i64,
) -> Res<Page> {
    let mut cond = vec!["1=1".to_string()];
    let mut args: Vec<Value> = Vec::new();
    let q = query.trim();
    if !q.is_empty() {
        // instr() memperlakukan % dan _ sebagai karakter biasa.
        cond.push("(instr(lower(p.name), lower(?)) > 0 OR p.barcode = ?)".into());
        args.push(q.to_string().into());
        args.push(q.to_string().into());
    }
    if let Some(c) = category {
        cond.push(
            "EXISTS(SELECT 1 FROM product_categories pc WHERE pc.product_id = p.id AND pc.category_id = ?)"
                .into(),
        );
        args.push(c.into());
    }
    let cond = cond.join(" AND ");
    let total = conn.query_row(
        &format!("SELECT COUNT(*) FROM products p WHERE {cond}"),
        params_from_iter(args.iter()),
        |r| r.get(0),
    )?;
    args.push(limit.clamp(1, 200).into());
    args.push(offset.max(0).into());
    let mut st = conn.prepare(&format!(
        "{SELECT} WHERE {cond} ORDER BY p.name COLLATE NOCASE, p.id LIMIT ? OFFSET ?"
    ))?;
    let rows = st.query_map(params_from_iter(args.iter()), map_product)?;
    Ok(Page { items: rows.collect::<Result<_, _>>()?, total })
}

pub fn by_barcode(conn: &Connection, code: &str) -> Res<Option<Product>> {
    Ok(conn
        .query_row(&format!("{SELECT} WHERE p.barcode = ?1"), [code.trim()], map_product)
        .optional()?)
}

pub fn by_ids(conn: &Connection, ids: &[i64]) -> Res<Vec<Product>> {
    let mut st = conn.prepare(&format!("{SELECT} WHERE p.id = ?1"))?;
    let mut out = Vec::new();
    for id in ids {
        if let Some(p) = st.query_row([id], map_product).optional()? {
            out.push(p);
        }
    }
    Ok(out)
}

pub fn save(conn: &Connection, input: &ProductInput) -> Res<i64> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return err("name_invalid");
    }
    if !(0..=MAX_PRICE).contains(&input.price) {
        return err("price_invalid");
    }
    let mut cats = input.category_ids.clone();
    cats.sort_unstable();
    cats.dedup();
    if cats.is_empty() || cats.len() > 3 {
        return err("categories_range");
    }
    // Barcode disimpan sebagai teks: nol di depan tetap ada.
    let barcode = input.barcode.as_deref().map(str::trim).filter(|b| !b.is_empty());
    if let Some(b) = barcode {
        let taken: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM products WHERE barcode = ?1 AND id != ?2)",
            params![b, input.id.unwrap_or(-1)],
            |r| r.get(0),
        )?;
        if taken {
            return err("barcode_taken");
        }
    }
    let exists = |table: &str, id: i64| -> Res<bool> {
        Ok(conn.query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE id = ?1)"),
            [id],
            |r| r.get(0),
        )?)
    };
    if !exists("units", input.unit_id)? {
        return err("unit_required");
    }
    for c in &cats {
        if !exists("categories", *c)? {
            return err("categories_range");
        }
    }
    let tx = conn.unchecked_transaction()?;
    let id = match input.id {
        Some(id) => {
            let n = tx.execute(
                "UPDATE products SET name=?1, barcode=?2, price=?3, unit_id=?4 WHERE id=?5",
                params![name, barcode, input.price, input.unit_id, id],
            )?;
            if n == 0 {
                return err("not_found");
            }
            tx.execute("DELETE FROM product_categories WHERE product_id = ?1", [id])?;
            id
        }
        None => {
            tx.execute(
                "INSERT INTO products(name, barcode, price, unit_id) VALUES(?1,?2,?3,?4)",
                params![name, barcode, input.price, input.unit_id],
            )?;
            tx.last_insert_rowid()
        }
    };
    for c in cats {
        tx.execute(
            "INSERT INTO product_categories(product_id, category_id) VALUES(?1, ?2)",
            [id, c],
        )?;
    }
    tx.commit()?;
    Ok(id)
}

pub fn delete(conn: &Connection, id: i64) -> Res<()> {
    conn.execute("DELETE FROM products WHERE id = ?1", [id])?;
    Ok(())
}
