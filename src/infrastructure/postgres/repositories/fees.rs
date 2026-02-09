use std::sync::Arc;

use anyhow::Result;
use axum::async_trait;
use bigdecimal::BigDecimal;
use chrono::NaiveDateTime;
use diesel::{insert_into, prelude::*};

use crate::{
    domain::{entities::fee::FeeEntity, repositories::fees::FeeRepository},
    infrastructure::postgres::{postgres_connector::PgPoolSquad, schema::fees},
};

pub struct FeePostgres {
    db_pool: Arc<PgPoolSquad>,
}

impl FeePostgres {
    pub fn new(db_pool: Arc<PgPoolSquad>) -> Self {
        Self { db_pool }
    }
}

#[derive(Insertable)]
#[diesel(table_name = fees)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct AddFeeRow {
    pub fee_type: String,
    pub rate: BigDecimal,
    pub active: bool,
    pub updated_by: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}
impl From<&FeeEntity> for AddFeeRow {
    fn from(entity: &FeeEntity) -> Self {
        Self {
            fee_type: entity.fee_type.clone(),
            rate: entity.rate.clone(),
            active: entity.active,
            updated_by: entity.updated_by.clone(),
            created_at: entity.created_at,
            updated_at: entity.updated_at,
        }
    }
}

#[async_trait]
impl FeeRepository for FeePostgres {
    async fn add_fee_policy(&self, fee: FeeEntity) -> Result<i64> {
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let row = AddFeeRow::from(&fee);
        let result = insert_into(fees::table)
            .values(&row)
            .returning(fees::fee_id)
            .get_result::<i64>(&mut conn)?;

        Ok(result)
    }
}
