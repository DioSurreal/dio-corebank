use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClearingJobStatus {
    SUCCESSFUL,
    UNSUCCESSFUL,
}

impl ToString for ClearingJobStatus {
     fn to_string(&self) -> String {
        match self {
            ClearingJobStatus::SUCCESSFUL => "SUCCESSFUL".to_string(),
            ClearingJobStatus::UNSUCCESSFUL => "UNSUCCESSFUL".to_string(),
           
        }
    }
}