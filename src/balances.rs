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

    pub fn transfer(
        &mut self,
        payer: String,
        payee: String,
        amount: u128,
    ) -> Result<(), &'static str> {
        let payer_balance = self.get_balance(&payer);
        let payee_balance = self.get_balance(&payee);

        let new_payer_balance = payer_balance
            .checked_sub(amount)
            .ok_or("Insufficient balance");
        let new_payee_balance = payee_balance.checked_add(amount).ok_or("Overflow");

        self.balances.insert(payer, new_payer_balance?);
        self.balances.insert(payee, new_payee_balance?);

        Ok(())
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

#[test]
fn transfer_balance() {
    let mut pallet = Pallet::new();

    assert_eq!(
        pallet.transfer("leo".to_string(), "test".to_string(), 10),
        Err("Insufficient balance")
    );

    pallet.set_balance(&"leo".to_string(), 10);

    assert_eq!(
        pallet.transfer("leo".to_string(), "test".to_string(), 10),
        Ok(())
    );

    assert_eq!(pallet.get_balance(&"leo".to_string()), 0);
    assert_eq!(pallet.get_balance(&"test".to_string()), 10);

    pallet.set_balance(&"overflow_test".to_string(), u128::MAX);

    assert_eq!(
        pallet.transfer("test".to_string(), "overflow_test".to_string(), 1),
        Err("Overflow")
    );
}
