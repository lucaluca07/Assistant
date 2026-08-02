use serde::{Deserialize, Serialize};
use tauri::State;

use crate::trading::{
    error::TradingError,
    models::{PreflightResult, SavedTrade, SellProposal, TradeDraft},
    service::TradingService,
    TradingState,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandError {
    pub code: String,
    pub message: String,
    pub field: Option<String>,
}

impl From<TradingError> for CommandError {
    fn from(err: TradingError) -> Self {
        Self {
            code: match err {
                TradingError::Database(_) => "database_error".into(),
                TradingError::AccountAlreadyExists => "account_already_exists".into(),
                TradingError::Calculation(_) => "calculation_error".into(),
                TradingError::Trading(_) => "trading_error".into(),
            },
            message: err.to_string(),
            field: None,
        }
    }
}

#[tauri::command]
pub fn trading_get_status(state: State<'_, TradingState>) -> Result<bool, CommandError> {
    Ok(state.repository.active_account()?.is_some())
}

#[tauri::command]
pub fn trading_create_account(state: State<'_, TradingState>, name: String, cash_fen: i64) -> Result<(), CommandError> {
    state.repository.create_account(&name, cash_fen).map_err(CommandError::from)
}

#[tauri::command]
pub fn trading_get_positions(state: State<'_, TradingState>, symbol: String) -> Result<Vec<crate::trading::models::OpenLot>, CommandError> {
    let service = TradingService::new(state.repository.clone());
    service.positions(&symbol).map_err(CommandError::from)
}

#[tauri::command]
pub fn trading_preflight_trade(state: State<'_, TradingState>, draft: TradeDraft) -> Result<PreflightResult, CommandError> {
    let service = TradingService::new(state.repository.clone());
    service.preflight(&draft).map_err(CommandError::from)
}

#[tauri::command]
pub fn trading_save_trade(state: State<'_, TradingState>, draft: TradeDraft, confirmation_token: String) -> Result<SavedTrade, CommandError> {
    let service = TradingService::new(state.repository.clone());
    service.save_trade(draft, confirmation_token).map_err(CommandError::from)
}

#[tauri::command]
pub fn trading_get_sell_proposal(state: State<'_, TradingState>, symbol: String, quantity: i64) -> Result<SellProposal, CommandError> {
    let service = TradingService::new(state.repository.clone());
    service.fifo_sell_proposal(&symbol, quantity).map_err(CommandError::from)
}

#[tauri::command]
pub fn trading_save_sell_trade(
    state: State<'_, TradingState>,
    draft: TradeDraft,
    confirmation_token: String,
    proposal: SellProposal,
) -> Result<SavedTrade, CommandError> {
    let service = TradingService::new(state.repository.clone());
    service.save_sell_trade(draft, confirmation_token, proposal).map_err(CommandError::from)
}
