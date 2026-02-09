use std::sync::Arc;

use anyhow::{anyhow, Result};
use axum::async_trait;
use bigdecimal::BigDecimal;
use chrono::NaiveDateTime;
use diesel::{insert_into, prelude::*};

use crate::{
    domain::{
        entities::cheque_transaction::{ChequeTransactionEntity, GetChequeTransactionEntity},
        repositories::cheque_transaction::ChequeTransactionRepository,
        value_objects::{cheque_status::ChequeStatus, money_type::Money},
    },
    infrastructure::postgres::{postgres_connector::PgPoolSquad, schema::cheque_transactions},
};

pub struct ChequeTransactionPostgres {
    db_pool: Arc<PgPoolSquad>,
}

impl ChequeTransactionPostgres {
    pub fn new(db_pool: Arc<PgPoolSquad>) -> Self {
        Self { db_pool }
    }
}

#[derive(Insertable)]
#[diesel(table_name = cheque_transactions)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct AddChequeRow {
    pub cheque_number: String,
    pub issuing_bank_code: String,
    pub issuing_account_number: String,
    pub amount: BigDecimal,
    pub depositor_account_id: i64,
    pub status: String,
    pub received_at: NaiveDateTime,
}

impl From<&ChequeTransactionEntity> for AddChequeRow {
    fn from(entity: &ChequeTransactionEntity) -> Self {
        Self {
            cheque_number: entity.cheque_number.clone(),
            issuing_bank_code: entity.issuing_bank_code.clone(),
            issuing_account_number: entity.issuing_account_number.clone(),
            amount: entity.amount.amount().clone(),
            depositor_account_id: entity.depositor_account_id,
            status: entity.status.to_string(),
            received_at: entity.received_at,
        }
    }
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = cheque_transactions)]
struct ChequeRow {
    pub cheque_id: i64,
    pub cheque_number: String,
    pub issuing_bank_code: String,
    pub issuing_account_number: String,
    pub amount: BigDecimal,
    pub depositor_account_id: i64,
    pub status: String,
    pub received_at: NaiveDateTime,
    pub cleared_at: Option<NaiveDateTime>,
    pub settled_at: Option<NaiveDateTime>,
}

impl TryFrom<ChequeRow> for GetChequeTransactionEntity {
    type Error = anyhow::Error;

    fn try_from(row: ChequeRow) -> Result<Self, Self::Error> {
        let amount = Money::new(row.amount).map_err(|e| anyhow!("invalid amount: {e}"))?;

        let status = match row.status.as_str() {
            "RECEIVED" => ChequeStatus::Received,
            "PENDING_CLEARING" => ChequeStatus::PendingClearing,
            "CLEARED" => ChequeStatus::Cleared,
            "RETURNED" => ChequeStatus::Returned,
            "SETTLED" => ChequeStatus::Settled,
            "CANCELLED" => ChequeStatus::Cancelled,
            other => return Err(anyhow!("unknown cheque status: {other}")),
        };

        Ok(GetChequeTransactionEntity {
            cheque_id: row.cheque_id,
            cheque_number: row.cheque_number,
            issuing_bank_code: row.issuing_bank_code,
            issuing_account_number: row.issuing_account_number,
            amount,
            depositor_account_id: row.depositor_account_id,
            status,
            received_at: row.received_at,
            cleared_at: row.cleared_at,
            settled_at: row.settled_at,
        })
    }
}

#[async_trait]
impl ChequeTransactionRepository for ChequeTransactionPostgres {
    async fn recive_cheque_transaction(&self, cheque: ChequeTransactionEntity) -> Result<i64> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let row = AddChequeRow::from(&cheque);

        let result: i64 = insert_into(cheque_transactions::table)
            .values(&row)
            .returning(cheque_transactions::cheque_id)
            .get_result::<i64>(&mut conn)?;

        Ok(result)
    }

    async fn update_cleared_settleed(&self, cheque_id: i64) -> Result<i64> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let result = diesel::update(cheque_transactions::table)
            .filter(cheque_transactions::cheque_id.eq(cheque_id))
            .set((
                cheque_transactions::cleared_at.eq(diesel::dsl::now),
                cheque_transactions::settled_at.eq(diesel::dsl::now),
            ))
            .returning(cheque_transactions::cheque_id)
            .get_result::<i64>(&mut conn)?;

        Ok(result)
    }
    async fn filter_other_issue_bank(&self) -> Result<Vec<GetChequeTransactionEntity>> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let rows = cheque_transactions::table
            .filter(cheque_transactions::issuing_bank_code.ne("DIO"))
            .filter(cheque_transactions::cleared_at.is_null())
            .filter(cheque_transactions::settled_at.is_null())
            .select(ChequeRow::as_select())
            .load::<ChequeRow>(&mut conn)?;

        let result = rows
            .into_iter()
            .map(GetChequeTransactionEntity::try_from)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(result)
    }
}
