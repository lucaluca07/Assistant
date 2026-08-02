use thiserror::Error;

#[derive(Debug, Error)]
pub enum TradingError {
    #[error("database error: {0}")]
    Database(String),
    #[error("account already exists")]
    AccountAlreadyExists,
    #[error("calculation error: {0}")]
    Calculation(String),
    #[error("trading error: {0}")]
    Trading(String),
}
