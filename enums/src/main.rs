enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 2,
        Coin::Dime => 2,
        Coin::Quarter => 4,
    }
}

fn main() {
    println!("{}", value_in_cents(Coin::Penny));
}
