fn main() {
    let s = String::from("Hello world");

    let s1 = &s[1..4];
    let s2 = &s[4..];

    println!("s1 {s1} and s2 {s2}");
    let first_word = first_word(&s);
    println!("first word index {first_word}");
}

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    return &s[..];
}
