use std::sync::Arc;

use anyhow::{Ok, Result, anyhow};
use axum::async_trait;
use bigdecimal::BigDecimal;
use chrono::NaiveDateTime;
use diesel::{insert_into, prelude::*};
use std::str::FromStr;

use crate::{
    domain::{
        entities::account::{AccountEntity, AddAccountEntity},
        repositories::accounts::AccountRepository,
        value_objects::{account_status::AccountStatus, money_type::Money},
    },
    infrastructure::postgres::{postgres_connector::PgPoolSquad, schema::accounts},
};

#[derive(Debug, Queryable, Selectable)]
#[diesel(table_name = accounts)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct AccountRow {
    account_id: i64,
    customer_id: i64,
    account_number: String,
    balance: BigDecimal,
    status: String,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}

impl TryFrom<AccountRow> for AccountEntity {
    type Error = anyhow::Error;

    fn try_from(row: AccountRow) -> Result<Self, Self::Error> {
        let balance = Money::new(row.balance).map_err(|e| anyhow!("invalid balance: {e}"))?;

        let status = match row.status.as_str() {
            "Active" => AccountStatus::Active,
            "Frozen" => AccountStatus::Frozen,
            "Closed" => AccountStatus::Closed,
            other => return Err(anyhow!("unknown account status: {other}")),
        };

        Ok(AccountEntity {
            account_id: row.account_id,
            customer_id: row.customer_id,
            account_number: row.account_number,
            balance,
            status,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}
#[derive(Debug, Insertable)]
#[diesel(table_name = accounts)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct AddAccountRow {
    customer_id: i64,
    account_number: String,
    balance: BigDecimal,
    status: String,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}

impl From<&AddAccountEntity> for AddAccountRow {
    fn from(entity: &AddAccountEntity) -> Self {
        Self {
            customer_id: entity.customer_id,
            account_number: entity.account_number.clone(),
            balance: entity.balance.amount().clone(),
            status: entity.status.to_string(),
            created_at: entity.created_at,
            updated_at: entity.updated_at,
        }
    }
}


pub struct AccountPostgres {
    db_pool: Arc<PgPoolSquad>,
}

impl AccountPostgres {
    pub fn new(db_pool: Arc<PgPoolSquad>) -> Self {
        Self { db_pool }
    }
}

#[async_trait]
impl AccountRepository for AccountPostgres {
    async fn check_account_exists(&self, account_number: String) -> Result<AccountEntity> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let result = accounts::table
            .filter(accounts::account_number.eq(account_number))
            .select(AccountRow::as_select())
            .first::<AccountRow>(&mut conn)?;

        Ok(result.try_into()?)
    }
    async fn update_account(&self, id: i64, balance: BigDecimal) -> Result<i64> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let result = diesel::update(accounts::table)
            .filter(accounts::account_id.eq(id))
            .set((
                accounts::balance.eq(balance),
                accounts::updated_at.eq(diesel::dsl::now),
            ))
            .returning(accounts::account_id)
            .get_result::<i64>(&mut conn)?;

        Ok(result)
    }
    async fn add_account(&self, account: AddAccountEntity) -> Result<i64> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let row = AddAccountRow::from(&account);

        let result: i64 = insert_into(accounts::table)
            .values(&row)
            .returning(accounts::account_id)
            .get_result::<i64>(&mut conn)?;

        Ok(result)

       
    }
}
