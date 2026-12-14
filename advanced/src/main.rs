// closures

fn main() {
    let tax = 18;

    let price_after_tax = |price| price + price * tax / 100;

    println!("price after tax {}", price_after_tax(100));

    let name = "Chandra";
    let greet = || println!("Hello {name}");
    greet();
    println!("{name}");

    let mut count = 0;
    let mut inc = || count += 1;
    inc();
    inc();
    println!("count value {count}");

    let data = vec![1, 2, 3];
    let consume = || println!("{:?}", data);
    consume();

    let filtered_data: Vec<u32> = data.iter().filter(|&&p| p > 2).map(|p| p * 2).collect();

    println!("{:?}", filtered_data)
}
