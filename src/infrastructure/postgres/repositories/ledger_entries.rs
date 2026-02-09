use std::sync::Arc;

use anyhow::{anyhow, Result};
use axum::async_trait;
use bigdecimal::BigDecimal;
use chrono::NaiveDateTime;
use diesel::{insert_into, prelude::*};

use crate::{
    domain::{
        entities::ledger_entries::{GetLedgerEntryEntity, LedgerEntryEntity},
        repositories::ledger_entries::LedgerEntryRepository,
        value_objects::{ledger_direction::LedgerDirection, money_type::Money},
    },
    infrastructure::postgres::{postgres_connector::PgPoolSquad, schema::ledger_entries},
};

pub struct LedgerEntriesPostgres {
    db_pool: Arc<PgPoolSquad>,
}

impl LedgerEntriesPostgres {
    pub fn new(db_pool: Arc<PgPoolSquad>) -> Self {
        Self { db_pool }
    }
}

#[derive(Insertable, Queryable)]
#[diesel(table_name = ledger_entries)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct AddLedgerEntryRow {
    pub transaction_id: i64,
    pub account_id: i64,
    pub direction: String,
    pub amount: BigDecimal,
    pub created_at: NaiveDateTime,
}
#[derive(Queryable, Selectable)]
#[diesel(table_name = ledger_entries)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct LedgerEntryRow {
    pub entry_id: i64,
    pub transaction_id: i64,
    pub account_id: i64,
    pub direction: String,
    pub amount: BigDecimal,
    pub created_at: NaiveDateTime,
}
impl From<&LedgerEntryEntity> for AddLedgerEntryRow {
    fn from(entity: &LedgerEntryEntity) -> Self {
        Self {
            transaction_id: entity.transaction_id,
            account_id: entity.account_id,
            direction: entity.direction.to_string(),
            amount: entity.amount.amount().clone(),
            created_at: entity.created_at,
        }
    }
}

impl TryFrom<LedgerEntryRow> for GetLedgerEntryEntity {
    type Error = anyhow::Error;

    fn try_from(row: LedgerEntryRow) -> Result<Self, Self::Error> {
        let amount = Money::new(row.amount).map_err(|e| anyhow!("invalid amount: {e}"))?;

        let direction = match row.direction.as_str() {
            "Debit" => LedgerDirection::Debit,
            "Credit" => LedgerDirection::Credit,
            other => return Err(anyhow!("unknown ledger direction: {other}")),
        };

        Ok(GetLedgerEntryEntity {
            entry_id: row.entry_id,
            transaction_id: row.transaction_id,
            account_id: row.account_id,
            direction,
            amount,
            created_at: row.created_at,
        })
    }
}

#[async_trait]
impl LedgerEntryRepository for LedgerEntriesPostgres {
    async fn booking_ledger(&self, ledger: LedgerEntryEntity) -> Result<i64> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let row = AddLedgerEntryRow::from(&ledger);
        let result = insert_into(ledger_entries::table)
            .values(&row)
            .returning(ledger_entries::entry_id)
            .get_result::<i64>(&mut conn)?;

        Ok(result)
    }
    async fn history_ledger(&self, account_id: i64) -> Result<GetLedgerEntryEntity>{
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let result = ledger_entries::table
            .filter(ledger_entries::account_id.eq(account_id))
            .select(LedgerEntryRow::as_select())
            .first::<LedgerEntryRow>(&mut conn)?;

        Ok(result.try_into()?)
    }
}
