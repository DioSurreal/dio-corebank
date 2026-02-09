use std::sync::Arc;

use anyhow::Result;
use axum::async_trait;
use bigdecimal::BigDecimal;
use chrono::NaiveDateTime;
use diesel::{insert_into, prelude::*};

use crate::{
    domain::{
        entities::clearing_cheque_batches::ClearingChequeBatchEntity,
        repositories::clearing_cheque_batches::ClearingchequeBatchRepository,
    },
    infrastructure::postgres::{postgres_connector::PgPoolSquad, schema::clearing_cheque_batch},
};

pub struct ClearingChequeBatchesPostgres {
    db_pool: Arc<PgPoolSquad>,
}

impl ClearingChequeBatchesPostgres {
    pub fn new(db_pool: Arc<PgPoolSquad>) -> Self {
        Self { db_pool }
    }
}

#[derive(Debug, Insertable)]
#[diesel(table_name = clearing_cheque_batch)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct AddClearingchequeBatchRow {
    pub cheque_id: i64,
    pub account_id: i64,
    pub amount: BigDecimal,
    pub bank_code: String,
    pub job_id: i64,
    pub status: String,
    pub created_at: NaiveDateTime,
}

impl From<&ClearingChequeBatchEntity> for AddClearingchequeBatchRow {
    fn from(entity: &ClearingChequeBatchEntity) -> Self {
        Self {
            cheque_id: entity.cheque_id,
            account_id: entity.account_id,
            amount: entity.amount.clone(),
            bank_code: entity.bank_code.clone(),
            job_id: entity.job_id,
            status: entity.status.to_string(),
            created_at: entity.created_at,
        }
    }
}

#[async_trait]
impl ClearingchequeBatchRepository for ClearingChequeBatchesPostgres {
    async fn clearing_batch_cheque(
        &self,
        clearing_cheque_batches: ClearingChequeBatchEntity,
    ) -> Result<()> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let row = AddClearingchequeBatchRow::from(&clearing_cheque_batches);

        insert_into(clearing_cheque_batch::table)
            .values(&row)
            .returning(clearing_cheque_batch::clearing_cheque_id)
            .get_result::<i64>(&mut conn)?;

        Ok(())
    }
    async fn updated_completed_jobs(&self, cheque_id: i64) -> Result<()> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        diesel::update(clearing_cheque_batch::table)
            .filter(clearing_cheque_batch::cheque_id.eq(cheque_id))
            .set((clearing_cheque_batch::completed_at.eq(diesel::dsl::now),))
            .returning(clearing_cheque_batch::cheque_id)
            .get_result::<i64>(&mut conn)?;

        Ok(())
    }

}
