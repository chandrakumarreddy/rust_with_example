use std::io;

fn main() {
    let arr = [1, 2, 3, 4, 5, 6];
    loop {
        let mut index = String::new();

        io::stdin().read_line(&mut index).expect("must be a value");

        let index: usize = match index.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        let element = match arr.get(index) {
            Some(v) => v,
            None => {
                println!("Index {index} out of bounds");
                continue;
            }
        };

        println!("Arr value at {index} is: {element}");
        break;
    }

    let mut current_value = 0;

    while current_value < 10 {
        println!("Current value {current_value}");
        current_value += 1;
    }

    for (index, element) in arr.iter().enumerate() {
        println!("array index {index} and value {element}");
    }
}
