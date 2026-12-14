fn main() {
    for item in ["Apple", "Dell"] {
        if inventory::in_stock(item) {
            println!("{item} : {}", payments::charge(500));
        } else {
            println!("{item}: out of stock");
        }
    }
}
