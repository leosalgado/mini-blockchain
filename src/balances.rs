use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Pallet {
    balances: BTreeMap<String, u128>,
}

impl Pallet {
    pub fn new() -> Self {
        Pallet {
            balances: BTreeMap::new(),
        }
    }

    pub fn set_balance(&mut self, account: &String, amount: u128) {
        self.balances.insert(account.to_string(), amount);
    }

    pub fn get_balance(&self, account: &String) -> u128 {
        *self.balances.get(account).unwrap_or(&0)
    }
}

#[test]
fn balances() {
    let mut pallet = Pallet::new();
    assert_eq!(pallet.get_balance(&"test".to_string()), 0);
    pallet.set_balance(&"test".to_string(), 100_000);
    assert_eq!(pallet.get_balance(&"test".to_string()), 100_000);
    assert_eq!(pallet.get_balance(&"test2".to_string()), 0);
}
