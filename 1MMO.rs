fn main() {
    let v: () = {
        let mut x = 1;
        x += 2;
        let _ = x;
    };
    assert_eq!(v, ());

    println!(" v is {:?}", v);
}