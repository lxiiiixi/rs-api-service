use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub enum ErrorCode {
    InvalidParam = 10001,
    Unauthorized = 20001,
    DatabaseError = 50001,
}

impl ErrorCode {
    pub fn message(&self) -> &'static str {
        match self {
            ErrorCode::InvalidParam => "invalid parameter",
            ErrorCode::Unauthorized => "unauthorized",
            ErrorCode::DatabaseError => "database error",
        }
    }
}
