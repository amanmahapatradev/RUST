// ERROR : Borrowing an immutable object as mutuble
fn main() {
    let mut s: String = String::from("hello, ");

    borrow_object(&mut s);
    println!("{}", s);

}

fn borrow_object(_a: &mut String) {}