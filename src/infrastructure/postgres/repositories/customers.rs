use std::sync::Arc;

use anyhow::Result;
use axum::async_trait;
use chrono::NaiveDateTime;
use diesel::{insert_into, prelude::*};

use crate::{
    domain::{entities::customer::{self, CustomerEntity}, repositories::customers::CustomerRepository},
    infrastructure::postgres::{postgres_connector::PgPoolSquad, schema::customers},
};

pub struct CustomerPostgres {
    db_pool: Arc<PgPoolSquad>,
}

impl CustomerPostgres {
    pub fn new(db_pool: Arc<PgPoolSquad>) -> Self {
        Self { db_pool }
    }
}

#[derive(Insertable)]
#[diesel(table_name = customers)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct AddCustomerRow {
    pub name: String,
    pub status: String,
    pub created_at: NaiveDateTime,
}

impl From<&CustomerEntity> for AddCustomerRow {
    fn from(entity: &CustomerEntity) -> Self {
        Self {
            name: entity.name.clone(),
            status: entity.status.to_string(),
            created_at: entity.created_at,
        }
    }
}

#[async_trait]
impl CustomerRepository for CustomerPostgres {
    async fn add_customer(&self, customer: CustomerEntity) -> Result<i64>{
        let mut conn = Arc::clone(&self.db_pool).get()?;

        let row = AddCustomerRow::from(&customer);
        let result = insert_into(customers::table)
            .values(&row)
            .returning(customers::customer_id)
            .get_result::<i64>(&mut conn)?;

        Ok(result)        
    }

}
