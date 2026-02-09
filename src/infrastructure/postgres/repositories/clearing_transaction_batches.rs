use std::sync::Arc;

use anyhow::Result;
use axum::async_trait;
use bigdecimal::BigDecimal;
use chrono::NaiveDateTime;
use diesel::{insert_into, prelude::*};

use crate::{
    domain::{
        entities::{ clearing_transactions_batches::ClearingTransactionBatchEntity},
        repositories::{ clearing_transactions_batches::ClearingTransactionBatchRepository},
    },
    infrastructure::postgres::{postgres_connector::PgPoolSquad, schema::{clearing_transactions_batch}},
};

pub struct ClearingTransactionBatchesPostgres {
    db_pool: Arc<PgPoolSquad>,
}

impl ClearingTransactionBatchesPostgres {
    pub fn new(db_pool: Arc<PgPoolSquad>) -> Self {
        Self { db_pool }
    }
}



#[derive(Debug, Insertable)]
#[diesel(table_name = clearing_transactions_batch)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct AddClearingTransactionBatchRow {
    pub transaction_id: i64,
    pub account_id: i64,
    pub amount: BigDecimal,
    pub bank_code: String,
    pub job_id: i64,
    pub status: String,
    pub created_at: NaiveDateTime,
}

impl From<&ClearingTransactionBatchEntity> for AddClearingTransactionBatchRow {
    fn from(entity: &ClearingTransactionBatchEntity) -> Self {
        Self {
            transaction_id: entity.transaction_id,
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
impl ClearingTransactionBatchRepository for ClearingTransactionBatchesPostgres {
    async fn clearing_batch_transaction(
        &self,
        clearing_transaction_batch: ClearingTransactionBatchEntity,
    ) -> Result<()>{
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let row = AddClearingTransactionBatchRow::from(&clearing_transaction_batch);

        insert_into(clearing_transactions_batch::table)
            .values(&row)
            .returning(clearing_transactions_batch::clearing_item_id)
            .get_result::<i64>(&mut conn)?;

        Ok(())
    }
    async fn updated_completed_jobs(&self, tx_id: i64) -> Result<()> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        diesel::update(clearing_transactions_batch::table)
            .filter(clearing_transactions_batch::clearing_item_id.eq(tx_id))
            .set((clearing_transactions_batch::completed_at.eq(diesel::dsl::now),))
            .returning(clearing_transactions_batch::clearing_item_id)
            .get_result::<i64>(&mut conn)?;

        Ok(())
    }


}
