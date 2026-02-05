use std::fmt;
use crate::{Balance, Name, Storage};

#[derive(Debug)]
pub enum BalanceManagerError {
    UserNotFound(Name),
    NotEnoughMoney{required: i64, available: i64},
}

impl fmt::Display for BalanceManagerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BalanceManagerError::UserNotFound(name) => {
                write!(f, "пользователь не найден: {name}")
            }
            BalanceManagerError::NotEnoughMoney { required, available } => {
                write!(
                    f,
                    "не достаточно средств: требуется {required}, доступно {available}"
                )
            }
        }
    }
}

pub trait BalanceManager {
    fn deposit(&mut self, name: &Name, amount: Balance) -> Result<(), BalanceManagerError>;
    fn withdraw(&mut self, name: &Name, amount: Balance) -> Result<(), BalanceManagerError>;
}

impl BalanceManager for Storage {
    fn deposit(&mut self, name: &Name, amount: Balance) -> Result<(), BalanceManagerError> {
        if let Some(balance) = self.accounts.get_mut(name) {
            *balance += amount;
            Ok(())
        } else {
            Err(BalanceManagerError::UserNotFound(name.clone()))
        }
    }

    fn withdraw(&mut self, name: &Name, amount: Balance) -> Result<(), BalanceManagerError> {
        if let Some(balance) = self.accounts.get_mut(name) {
            if *balance >= amount {
                *balance -= amount;
                Ok(())
            } else {
                Err(BalanceManagerError::NotEnoughMoney {required: amount, available: *balance})
            }
        } else {
            Err(BalanceManagerError::UserNotFound(name.clone()))
        }
    }
}