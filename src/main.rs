mod balances;

fn main() {
    let mut pallet = balances::Pallet::new();
    println!("{:?}", pallet);
    let username = String::from("Leo");
    pallet.set_balance(&username, 7000);
    let balance = pallet.get_balance(&username);
    println!("Balance: {}", balance);
}
