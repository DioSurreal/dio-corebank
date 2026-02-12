

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransactionStatus {
    PENDING,
    COMPLETED,
    FAILED,
}

impl ToString for TransactionStatus {
     fn to_string(&self) -> String {
        match self {
            TransactionStatus::PENDING => "PENDING".to_string(),
            TransactionStatus::COMPLETED => "COMPLETED".to_string(),
            TransactionStatus::FAILED => "FAILED".to_string(),
           
        }
    }
}