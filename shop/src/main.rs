use shop::{payment, price_with_tax};

fn main() {
    println!("Hello, world! {}", price_with_tax(32));
    payment::charge(32);
}
