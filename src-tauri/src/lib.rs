mod auth;
mod backup;
mod catalog;
mod db;
mod error;
mod sales;
#[cfg(test)]
mod tests;

use auth::{Login, User};
use error::{err, AppError, Res};
use rusqlite::Connection;
use serde::Serialize;
use std::{
    io::{Read, Write},
    path::PathBuf,
    sync::{Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};

const MAX_BACKUP_BYTES: u64 = 200 * 1024 * 1024;
const MAX_QRIS_CHARS: usize = 4 * 1024 * 1024;

struct AppState {
    db: Mutex<Connection>,
    session: Mutex<Option<i64>>,
    dir: PathBuf,
}

impl AppState {
    fn db(&self) -> MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn set_session(&self, id: Option<i64>) {
        *self.session.lock().unwrap_or_else(|e| e.into_inner()) = id;
    }
    /// Semua hak akses diperiksa di sini, berdasarkan data di database.
    fn user(&self, conn: &Connection) -> Res<User> {
        let id = *self.session.lock().unwrap_or_else(|e| e.into_inner());
        match id {
            Some(id) => match auth::find_user(conn, id)? {
                Some(u) => Ok(u),
                None => err("not_logged_in"),
            },
            None => err("not_logged_in"),
        }
    }
    fn admin(&self, conn: &Connection) -> Res<User> {
        let u = self.user(conn)?;
        if u.role != "admin" {
            return err("forbidden");
        }
        Ok(u)
    }
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

#[derive(Serialize)]
struct Boot {
    needs_setup: bool,
    store_name: String,
    user: Option<User>,
}

#[tauri::command(async)]
fn boot(s: State<AppState>) -> Res<Boot> {
    let c = s.db();
    Ok(Boot {
        needs_setup: !auth::has_users(&c)?,
        store_name: db::get_setting(&c, "store_name")?.unwrap_or_default(),
        user: s.user(&c).ok(),
    })
}

#[tauri::command(async)]
fn create_admin(s: State<AppState>, username: String, password: String) -> Res<User> {
    let c = s.db();
    let u = auth::create_first_admin(&c, &username, &password)?;
    s.set_session(Some(u.id));
    Ok(u)
}

#[tauri::command(async)]
fn login(
    s: State<AppState>,
    username: String,
    password: String,
    save: bool,
    pin: Option<String>,
) -> Res<Login> {
    let c = s.db();
    let l = auth::login(&c, &username, &password, save, pin.as_deref())?;
    s.set_session(Some(l.user.id));
    Ok(l)
}

#[tauri::command(async)]
fn login_saved(s: State<AppState>, token: String, pin: Option<String>) -> Res<User> {
    let c = s.db();
    let u = auth::login_saved(&c, &token, pin.as_deref())?;
    s.set_session(Some(u.id));
    Ok(u)
}

#[tauri::command(async)]
fn forget_saved(s: State<AppState>, token: String) -> Res<()> {
    auth::forget_saved(&s.db(), &token)
}

#[tauri::command(async)]
fn logout(s: State<AppState>) {
    s.set_session(None);
}

#[tauri::command(async)]
fn list_sellers(s: State<AppState>) -> Res<Vec<User>> {
    let c = s.db();
    s.admin(&c)?;
    auth::list_sellers(&c)
}

#[tauri::command(async)]
fn create_seller(s: State<AppState>, username: String, password: String) -> Res<User> {
    let c = s.db();
    s.admin(&c)?;
    auth::create_seller(&c, &username, &password)
}

#[tauri::command(async)]
fn reset_seller_password(s: State<AppState>, id: i64, password: String) -> Res<()> {
    let c = s.db();
    s.admin(&c)?;
    auth::reset_seller_password(&c, id, &password)
}

#[tauri::command(async)]
fn delete_seller(s: State<AppState>, id: i64) -> Res<()> {
    let c = s.db();
    s.admin(&c)?;
    auth::delete_seller(&c, id)
}

#[tauri::command(async)]
fn list_named(s: State<AppState>, kind: String) -> Res<Vec<catalog::Named>> {
    let c = s.db();
    s.user(&c)?;
    catalog::list_named(&c, catalog::Kind::parse(&kind)?)
}

#[tauri::command(async)]
fn add_named(s: State<AppState>, kind: String, name: String) -> Res<i64> {
    let c = s.db();
    s.admin(&c)?;
    catalog::add_named(&c, catalog::Kind::parse(&kind)?, &name)
}

#[tauri::command(async)]
fn delete_named(s: State<AppState>, kind: String, id: i64) -> Res<()> {
    let c = s.db();
    s.admin(&c)?;
    catalog::delete_named(&c, catalog::Kind::parse(&kind)?, id)
}

#[tauri::command(async)]
fn search_products(
    s: State<AppState>,
    query: String,
    category: Option<i64>,
    limit: i64,
    offset: i64,
) -> Res<catalog::Page> {
    let c = s.db();
    s.user(&c)?;
    catalog::search(&c, &query, category, limit, offset)
}

#[tauri::command(async)]
fn product_by_barcode(s: State<AppState>, code: String) -> Res<Option<catalog::Product>> {
    let c = s.db();
    s.user(&c)?;
    catalog::by_barcode(&c, &code)
}

#[tauri::command(async)]
fn products_by_ids(s: State<AppState>, ids: Vec<i64>) -> Res<Vec<catalog::Product>> {
    let c = s.db();
    s.user(&c)?;
    catalog::by_ids(&c, &ids)
}

#[tauri::command(async)]
fn save_product(s: State<AppState>, input: catalog::ProductInput) -> Res<i64> {
    let c = s.db();
    s.user(&c)?;
    catalog::save(&c, &input)
}

#[tauri::command(async)]
fn delete_product(s: State<AppState>, id: i64) -> Res<()> {
    let c = s.db();
    s.user(&c)?;
    catalog::delete(&c, id)
}

#[tauri::command(async)]
fn checkout(
    s: State<AppState>,
    lines: Vec<sales::CartLine>,
    method: String,
    received: i64,
    expected_total: i64,
) -> Res<sales::Receipt> {
    let c = s.db();
    let u = s.user(&c)?;
    if method == "qris" && db::get_setting(&c, "qris")?.is_none() {
        return err("qris_missing");
    }
    sales::checkout(&c, &u.username, &lines, &method, received, expected_total, now())
}

#[tauri::command(async)]
fn history(
    s: State<AppState>,
    filter: sales::HistoryFilter,
    limit: i64,
    offset: i64,
) -> Res<sales::TrxPage> {
    let c = s.db();
    s.user(&c)?;
    sales::history(&c, &filter, limit, offset)
}

#[tauri::command(async)]
fn transaction_detail(s: State<AppState>, id: i64) -> Res<sales::TrxDetail> {
    let c = s.db();
    s.user(&c)?;
    sales::detail(&c, id)
}

#[tauri::command(async)]
fn set_store_name(s: State<AppState>, name: String) -> Res<()> {
    let c = s.db();
    s.admin(&c)?;
    let name = name.trim();
    if name.chars().count() > 60 {
        return err("name_invalid");
    }
    db::set_setting(&c, "store_name", name)
}

#[tauri::command(async)]
fn get_qris(s: State<AppState>) -> Res<Option<String>> {
    let c = s.db();
    s.user(&c)?;
    db::get_setting(&c, "qris")
}

#[tauri::command(async)]
fn set_qris(s: State<AppState>, data_url: String) -> Res<()> {
    let c = s.db();
    s.admin(&c)?;
    let ok = ["data:image/png;base64,", "data:image/jpeg;base64,", "data:image/webp;base64,"]
        .iter()
        .any(|p| data_url.starts_with(p));
    if !ok || data_url.len() > MAX_QRIS_CHARS {
        return err("image_invalid");
    }
    db::set_setting(&c, "qris", &data_url)
}

/// Mengembalikan false bila pengguna membatalkan dialog simpan.
#[tauri::command(async)]
fn export_backup(app: AppHandle, s: State<AppState>, password: String) -> Res<bool> {
    let data = {
        let c = s.db();
        s.admin(&c)?;
        backup::create(&c, &password, &s.dir)?
    };
    let name = format!("cadangan-{}.kasirin", now());
    let Some(path) = app.dialog().file().set_file_name(name).blocking_save_file() else {
        return Ok(false);
    };
    let mut opts = OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    let mut f = app.fs().open(path, opts)?;
    f.write_all(&data)?;
    f.sync_all()?;
    Ok(true)
}

#[tauri::command(async)]
fn pick_backup(app: AppHandle) -> Option<FilePath> {
    app.dialog().file().blocking_pick_file()
}

#[tauri::command(async)]
fn import_backup(app: AppHandle, s: State<AppState>, path: FilePath, password: String) -> Res<()> {
    {
        // Tanpa login hanya boleh di perangkat baru yang belum punya akun.
        let c = s.db();
        if auth::has_users(&c)? {
            s.admin(&c)?;
        }
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    let mut data = Vec::new();
    app.fs()
        .open(path, opts)?
        .take(MAX_BACKUP_BYTES)
        .read_to_end(&mut data)?;
    let mut c = s.db();
    backup::restore(&mut c, &data, &password, &s.dir, now())?;
    s.set_session(None);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let conn = db::open(&dir.join("kasirin.db")).map_err(|e: AppError| e.0)?;
            app.manage(AppState { db: Mutex::new(conn), session: Mutex::new(None), dir });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            boot, create_admin, login, login_saved, forget_saved, logout,
            list_sellers, create_seller, reset_seller_password, delete_seller,
            list_named, add_named, delete_named,
            search_products, product_by_barcode, products_by_ids, save_product, delete_product,
            checkout, history, transaction_detail,
            set_store_name, get_qris, set_qris,
            export_backup, pick_backup, import_backup
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan aplikasi");
}
