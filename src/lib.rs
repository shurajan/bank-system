mod storage;
pub mod balance_manager;

use std::collections::HashMap;

pub type Name = String;
pub type Balance = i64;

pub struct Storage {
    accounts: HashMap<Name, Balance>,
}
