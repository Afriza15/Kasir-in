use crate::{auth, backup, catalog, db, sales};
use rusqlite::Connection;

fn fresh() -> Connection {
    let c = Connection::open_in_memory().unwrap();
    db::init(&c).unwrap();
    c
}

fn item(name: &str, barcode: Option<&str>, price: i64, cats: Vec<i64>) -> catalog::ProductInput {
    catalog::ProductInput {
        id: None,
        name: name.into(),
        barcode: barcode.map(Into::into),
        price,
        unit_id: 1,
        category_ids: cats,
    }
}

fn code<T>(r: crate::error::Res<T>) -> String {
    r.err().expect("seharusnya gagal").0
}

#[test]
fn login_dan_akun_tersimpan() {
    let c = fresh();
    auth::create_first_admin(&c, "bos", "rahasia1").unwrap();
    assert_eq!(code(auth::create_first_admin(&c, "lain", "rahasia1")), "forbidden");
    assert_eq!(code(auth::login(&c, "bos", "salah!!", false, None)), "login_failed");
    assert_eq!(code(auth::login(&c, "bos", "rahasia1", true, None)), "pin_invalid");
    let token = auth::login(&c, "bos", "rahasia1", true, Some("1234")).unwrap().token.unwrap();
    assert_eq!(code(auth::login_saved(&c, &token, None)), "pin_wrong");
    assert_eq!(auth::login_saved(&c, &token, Some("1234")).unwrap().role, "admin");
    for _ in 0..4 {
        assert_eq!(code(auth::login_saved(&c, &token, Some("0000"))), "pin_wrong");
    }
    assert_eq!(code(auth::login_saved(&c, &token, Some("0000"))), "session_expired");
    assert_eq!(code(auth::login_saved(&c, &token, Some("1234"))), "session_expired");
}

#[test]
fn aturan_barang() {
    let c = fresh();
    let k3 = catalog::add_named(&c, catalog::Kind::Category, "Rokok").unwrap();
    let k4 = catalog::add_named(&c, catalog::Kind::Category, "Sabun").unwrap();
    assert_eq!(code(catalog::save(&c, &item("A", None, 1, vec![]))), "categories_range");
    assert_eq!(code(catalog::save(&c, &item("A", None, 1, vec![1, 2, k3, k4]))), "categories_range");
    catalog::save(&c, &item("Teh", Some("0012345678905"), 3000, vec![2])).unwrap();
    assert_eq!(catalog::by_barcode(&c, "0012345678905").unwrap().unwrap().name, "Teh");
    assert_eq!(code(catalog::save(&c, &item("B", Some("0012345678905"), 1, vec![1]))), "barcode_taken");
    catalog::save(&c, &item("C", Some(""), 1, vec![1])).unwrap();
    catalog::save(&c, &item("D", Some(""), 1, vec![1])).unwrap();
    assert_eq!(code(catalog::delete_named(&c, catalog::Kind::Category, 2)), "in_use");
    assert_eq!(code(catalog::delete_named(&c, catalog::Kind::Unit, 1)), "in_use");
}

#[test]
fn transaksi_dan_histori() {
    let c = fresh();
    let id = catalog::save(&c, &item("Kopi", None, 5000, vec![2])).unwrap();
    let line = || vec![sales::CartLine { product_id: id, qty: 3 }];
    assert_eq!(code(sales::checkout(&c, "ani", &line(), "cash", 10000, 15000, 100)), "money_short");
    assert_eq!(code(sales::checkout(&c, "ani", &line(), "cash", 20000, 999, 100)), "cart_changed");
    let r = sales::checkout(&c, "ani", &line(), "cash", 20000, 15000, 100).unwrap();
    assert_eq!((r.total, r.change), (15000, 5000));
    sales::checkout(&c, "budi", &line(), "qris", 0, 15000, 200).unwrap();
    catalog::delete(&c, id).unwrap();
    let all = sales::history(&c, &Default::default(), 50, 0).unwrap();
    assert_eq!(all.total, 2);
    assert_eq!(all.items[0].cashier, "budi");
    let f = sales::HistoryFilter { from: Some(0), to: Some(150), ..Default::default() };
    assert_eq!(sales::history(&c, &f, 50, 0).unwrap().total, 1);
    let f = sales::HistoryFilter { query: Some("kopi".into()), method: Some("qris".into()), ..Default::default() };
    assert_eq!(sales::history(&c, &f, 50, 0).unwrap().total, 1);
    assert_eq!(sales::detail(&c, r.id).unwrap().lines[0].name, "Kopi");
}

#[test]
fn pencarian_5000_barang() {
    let c = fresh();
    for i in 0..5000 {
        catalog::save(&c, &item(&format!("Barang {i:04}"), Some(&format!("899{i:010}")), 1000, vec![1])).unwrap();
    }
    let t = std::time::Instant::now();
    assert_eq!(catalog::search(&c, "barang 49", Some(1), 60, 0).unwrap().total, 100);
    assert!(catalog::by_barcode(&c, "8990000004999").unwrap().is_some());
    let ms = t.elapsed().as_millis();
    println!("pencarian 5000 barang: {ms} ms");
    assert!(ms < 500);
}

#[test]
fn backup_dan_pulihkan() {
    let dir = std::env::temp_dir().join(format!("kasirin-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let a = fresh();
    auth::create_first_admin(&a, "bos", "rahasia1").unwrap();
    let token = auth::login(&a, "bos", "rahasia1", true, Some("1234")).unwrap().token.unwrap();
    catalog::save(&a, &item("Roti", None, 2000, vec![1])).unwrap();
    db::set_setting(&a, "qris", "data:image/png;base64,AAAA").unwrap();
    let file = backup::create(&a, "kunci123", &dir).unwrap();

    let mut b = fresh();
    catalog::save(&b, &item("Lama", None, 1, vec![1])).unwrap();
    assert_eq!(code(backup::restore(&mut b, &file, "salah123", &dir, 1)), "backup_password");
    let mut rusak = file.clone();
    *rusak.last_mut().unwrap() ^= 1;
    assert!(backup::restore(&mut b, &rusak, "kunci123", &dir, 2).is_err());
    assert_eq!(catalog::search(&b, "Lama", None, 10, 0).unwrap().total, 1);

    backup::restore(&mut b, &file, "kunci123", &dir, 3).unwrap();
    assert_eq!(catalog::search(&b, "Lama", None, 10, 0).unwrap().total, 0);
    assert_eq!(catalog::search(&b, "Roti", None, 10, 0).unwrap().total, 1);
    assert!(db::get_setting(&b, "qris").unwrap().is_some());
    assert_eq!(code(auth::login_saved(&b, &token, Some("1234"))), "session_expired");
    assert!(dir.join("sebelum-pulihkan-3.db").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}
