// mut is used to make the variable as mutable
pub fn main() {
    let mut x = 1;
    x += 2; // 3

    assert_eq!(x,3);
    println!("Success");
}