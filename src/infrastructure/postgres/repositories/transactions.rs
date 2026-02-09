use std::sync::Arc;

use anyhow::{Result, anyhow};
use axum::async_trait;
use bigdecimal::BigDecimal;
use chrono::{NaiveDateTime, Local, Duration};
use diesel::{insert_into, prelude::*};

use crate::{
    domain::{
        entities::transaction::{AddTransactionEntity, TransactionEntity},
        repositories::transactions::TransactionRepository,
        value_objects::{
            money_type::Money, transaction_status::TransactionStatus,
            transaction_type::TransactionType,
        },
    },
    infrastructure::postgres::{postgres_connector::PgPoolSquad, schema::transactions},
};

pub struct TransactionPostgres {
    db_pool: Arc<PgPoolSquad>,
}

impl TransactionPostgres {
    pub fn new(db_pool: Arc<PgPoolSquad>) -> Self {
        Self { db_pool }
    }
}
#[derive(Debug, Queryable, Selectable)]
#[diesel(table_name = transactions)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct TransactionRow {
    pub transaction_id: i64,
    pub idempotency_key: String,
    pub transaction_type: String,
    pub channel: String,
    pub amount: BigDecimal,
    pub receiver_bank_code: String,
    pub from_account_id: Option<i64>,
    pub to_account_id: Option<i64>,
    pub status: String,
    pub requested_at: NaiveDateTime,
    pub completed_at: Option<NaiveDateTime>,
}

impl TryFrom<TransactionRow> for TransactionEntity {
    type Error = anyhow::Error;

    fn try_from(row: TransactionRow) -> Result<Self, Self::Error> {
        let amount = Money::new(row.amount).map_err(|e| anyhow!("invalid balance: {e}"))?;

        let status = match row.status.as_str() {
            "SUCCESSFUL" => TransactionStatus::SUCCESSFUL,
            "UNSUCCESSFUL" => TransactionStatus::UNSUCCESSFUL,
            other => return Err(anyhow!("unknown account status: {other}")),
        };
        let transaction_type = match row.transaction_type.as_str() {
            "DEPOSIT" => TransactionType::DEPOSIT,
            "WITHDRAW" => TransactionType::WITHDRAW,
            "TRANSFER" => TransactionType::TRANSFER,
            other => return Err(anyhow!("unknown account status: {other}")),
        };

        Ok(TransactionEntity {
            transaction_id: row.transaction_id,
            idempotency_key: row.idempotency_key,
            transaction_type,
            channel: row.channel,
            amount,
            receiver_bank_code: row.receiver_bank_code,
            from_account_id: row.from_account_id,
            to_account_id: row.to_account_id,
            status,
            requested_at: row.requested_at,
            completed_at: row.completed_at.unwrap_or_else(|| NaiveDateTime::from_timestamp_opt(0, 0).unwrap()),
        })
    }
}
#[derive(Debug, Insertable)]
#[diesel(table_name = transactions)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct AddTransactionRow {
    pub idempotency_key: String,
    pub transaction_type: String,
    pub channel: String,
    pub amount: BigDecimal,
    pub receiver_bank_code: String,
    pub from_account_id: Option<i64>,
    pub to_account_id: Option<i64>,
    pub status: String,
    pub requested_at : NaiveDateTime,
}

impl From<&AddTransactionEntity> for AddTransactionRow {
    fn from(entity: &AddTransactionEntity) -> Self {
        Self {
            idempotency_key: entity.idempotency_key.clone(),
            transaction_type: entity.transaction_type.to_string(),
            channel: entity.channel.clone(),
            amount: entity.amount.amount().clone(),
            receiver_bank_code: entity.receiver_bank_code.clone(),
            from_account_id: entity.from_account_id,
            to_account_id: entity.to_account_id,
            status: entity.status.to_string(),
            requested_at: entity.requested_at,
        }
    }
}

#[async_trait]
impl TransactionRepository for TransactionPostgres {
    async fn deposit(&self, transaction: AddTransactionEntity) -> Result<i64> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let row = AddTransactionRow::from(&transaction);

        let result: i64 = insert_into(transactions::table)
            .values(&row)
            .returning(transactions::transaction_id)
            .get_result::<i64>(&mut conn)?;

        Ok(result)
    }
    async fn withdraw(&self, transaction: AddTransactionEntity) -> Result<i64> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let row = AddTransactionRow::from(&transaction);

        let result: i64 = insert_into(transactions::table)
            .values(&row)
            .returning(transactions::transaction_id)
            .get_result::<i64>(&mut conn)?;

        Ok(result)
    }
    async fn transfer(&self, transaction: AddTransactionEntity) -> Result<i64> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let row = AddTransactionRow::from(&transaction);

        let result: i64 = insert_into(transactions::table)
            .values(&row)
            .returning(transactions::transaction_id)
            .get_result::<i64>(&mut conn)?;

        Ok(result)
    }
    async fn check_idempotency_key(&self, idempotency_key: String) -> Result<()> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let exists = diesel::select(diesel::dsl::exists(
            transactions::table.filter(transactions::idempotency_key.eq(idempotency_key)),
        ))
        .get_result::<bool>(&mut conn)?;

        if exists {
            return Err(anyhow!("idempotency_key already exists"));
        }

        Ok(())
    }
    async fn filter_other_issue_bank(&self) -> Result<Vec<TransactionEntity>> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let today = Local::now().date_naive();
        let start_of_day = today.and_hms_opt(0, 0, 0).unwrap();
        let end_of_day = start_of_day + Duration::days(1);

        let rows = transactions::table
            .filter(transactions::receiver_bank_code.ne("DIO"))
            .filter(transactions::completed_at.is_not_null())
            .filter(transactions::completed_at.ge(start_of_day))
            .filter(transactions::completed_at.lt(end_of_day))
            .select(TransactionRow::as_select())
            .load::<TransactionRow>(&mut conn)?;

        let result = rows
            .into_iter()
            .map(TransactionEntity::try_from)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(result)
    }
}
