use bigdecimal::BigDecimal;
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::domain::value_objects::{ cheque_status::ChequeStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClearingChequeBatchEntity {
    pub cheque_id: i64,
    pub account_id: i64,
    pub amount: BigDecimal,
    pub bank_code: String,
    pub job_id: i64,
    pub status: ChequeStatus,
    pub created_at: NaiveDateTime,
    pub completed_at: Option<NaiveDateTime>,
}