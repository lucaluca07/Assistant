pub mod error;
pub mod calculations;
pub mod market;
pub mod migrations;
pub mod models;
pub mod repository;
pub mod service;

use std::sync::Arc;

pub use repository::TradingRepository;

pub struct TradingState {
    pub repository: Arc<TradingRepository>,
}
