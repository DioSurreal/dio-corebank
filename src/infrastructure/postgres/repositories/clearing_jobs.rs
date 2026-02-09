use std::sync::Arc;

use anyhow::Result;
use axum::async_trait;
use chrono::NaiveDateTime;
use diesel::{insert_into, prelude::*};

use crate::{domain::{entities::clearing_jobs::{AddClearingJobEntity, ClearingJobEntity}, repositories::clearing_jobs::ClearingJobRepository}, infrastructure::postgres::{postgres_connector::PgPoolSquad, schema::clearing_jobs}};

pub struct ClearingJobPostgres {
    db_pool: Arc<PgPoolSquad>,
}

impl ClearingJobPostgres {
    pub fn new(db_pool: Arc<PgPoolSquad>) -> Self {
        Self { db_pool }
    }
}

#[derive(Debug, Insertable)]
#[diesel(table_name = clearing_jobs)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct AddClearingJobRow {
    pub clearing_type: String,
    pub status: String,
    pub created_at: NaiveDateTime,
}
impl From<&AddClearingJobEntity> for AddClearingJobRow {
    fn from(entity: &AddClearingJobEntity) -> Self {
        Self {
            clearing_type: entity.clearing_type.to_string(),
            status: entity.status.to_string(),
            created_at: entity.created_at,
            
        }
    }
}
#[async_trait]
impl ClearingJobRepository for ClearingJobPostgres {
    async fn booking_clearing_job(&self,clearing_job: AddClearingJobEntity) -> Result<()> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let row = AddClearingJobRow::from(&clearing_job);

        insert_into(clearing_jobs::table)
            .values(&row)
            .returning(clearing_jobs::job_id)
            .get_result::<i64>(&mut conn)?;


        Ok(())
    } 
    // async fn cheque_clearing_job(&self,cheque_clearing_job: ClearingChequeBatchEntity) -> Result<()> {


    //     Ok(())
    // } 
    // async fn transaction_clearing_job(&self,transaction_clearing_job: ClearingTransactionBatchEntity) -> Result<()> {


    //     Ok(())
    // }


}
