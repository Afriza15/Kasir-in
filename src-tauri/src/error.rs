use serde::{Serialize, Serializer};

/// Galat dikirim ke UI sebagai kode, lalu diterjemahkan (ID/EN) di frontend.
#[derive(Debug, PartialEq)]
pub struct AppError(pub String);

pub type Res<T> = Result<T, AppError>;

pub fn err<T>(code: &str) -> Res<T> {
    Err(AppError(code.to_string()))
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        AppError(format!("internal: {e}"))
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError(format!("internal: {e}"))
    }
}
