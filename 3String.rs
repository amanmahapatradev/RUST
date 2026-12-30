// String -> `String` type is defined in std and stored as a vector of bytes (Vec), but guranteed to always be a valid UTF-8 sequence. String is heap allocated, growable and not null terminated.

fn main () {
    let mut s: String = String::from("");
    s.push_str("hello, world");
    s.push('!');

    assert_eq!(s, "hello, world!");
    println!("{}",s);
    println!("Success!")
}