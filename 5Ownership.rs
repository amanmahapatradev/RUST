// Mutability -> It can be changed when ownership is transfered. It can't be changed when the ownership is not transfored.

fn main() {
    let s: String = String::from("hello, ");

    let mut s1 = s;
    s1.push_str("world");
    println!("Success!");
}