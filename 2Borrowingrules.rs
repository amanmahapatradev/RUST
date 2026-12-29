// OK: Borrowing a mutable object as immutable

fn main() {
    let mut s: String = String::from("hello, ");

    borrowing_object(&s);
    s.push_str("world");
    println!("Success!");
}

fn borrowing_object(_s: &String){}