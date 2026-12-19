use std::mem::size_of_val;

fn main() {
    let c1: char = 'a';
    assert_eq!(size_of_val(&c1),4);

    println!("{}", size_of_val(&c1));

    let c2: char = 'あ';
    assert_eq!(size_of_val(&c2),4);

    println!("{}", size_of_val(&c2));

    println!("!Success!");
}