use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};

use anyhow::Result;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Money {
    amount: BigDecimal,
}

impl Money {
    pub fn new(amount: BigDecimal) -> Result<Self, String> {
        if amount < BigDecimal::from(0) {
            return Err("Money cannot be negative".into());
        }
        Ok(Self { amount })
    }

    pub fn amount(&self) -> &BigDecimal {
        &self.amount
    }

    pub fn deposit(&self, amount: BigDecimal) -> Money {
        Money {
            amount: &self.amount + amount,
        }
    }

    pub fn withdraw(&self, amount: BigDecimal) -> Result<Money, MoneyError> {
        if self.amount < amount {
            return Err(MoneyError::Insufficient);
        }
        Ok(Money {
            amount: &self.amount - amount,
        })
    }
}
#[derive(Debug)]
pub enum MoneyError {
    Negative,
    Insufficient,
}