

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransactionStatus {
    SUCCESSFUL,
    UNSUCCESSFUL,
}

impl ToString for TransactionStatus {
     fn to_string(&self) -> String {
        match self {
            TransactionStatus::SUCCESSFUL => "SUCCESSFUL".to_string(),
            TransactionStatus::UNSUCCESSFUL => "UNSUCCESSFUL".to_string(),
           
        }
    }
}