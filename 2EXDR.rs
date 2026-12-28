fn main () {
    let x: i32 = 5;
    let y: &i32 = &x;

    assert_eq!(x,5);
    println!("{}", y);
}