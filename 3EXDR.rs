fn main() {
    let s: String = String::from("hello, ");

    borrow_object(&s);
    println!("Success");
}

fn borrow_object(_s: &String) {}