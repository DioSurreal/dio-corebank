use bigdecimal::BigDecimal;
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClearingTransactionBatchEntity {
    pub transaction_id: i64,
    pub account_id: i64,
    pub amount: BigDecimal,
    pub bank_code: String,
    pub job_id: i64,
    pub status: String,
    pub created_at: NaiveDateTime,
    pub completed_at: Option<NaiveDateTime>,
}
