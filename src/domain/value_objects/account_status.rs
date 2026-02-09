use serde::{Deserialize, Serialize};




#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AccountStatus {
    Active,
    Frozen,
    Closed,
}



impl ToString for AccountStatus {
     fn to_string(&self) -> String {
        match self {
            AccountStatus::Active => "Active".to_string(),
            AccountStatus::Frozen => "Frozen".to_string(),
            AccountStatus::Closed => "Closed".to_string(),
           
        }
    }
}