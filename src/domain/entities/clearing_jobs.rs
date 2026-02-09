use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{domain::value_objects::clearing_type::ClearingType, infrastructure::postgres::schema::clearing_jobs};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClearingJobEntity {
    pub job_id: i64,
    pub clearing_type: ClearingType,
    pub status: String,
    pub created_at: NaiveDateTime,
}
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, PartialEq)]
#[diesel(table_name = clearing_jobs)]
pub struct AddClearingJobEntity {
    pub clearing_type: ClearingType,
    pub status: String,
    pub created_at: NaiveDateTime,
}