// Solve in it 2 ways
// Don't let `println!` words
fn main() {
    never_return();
    println!("Failed!");
}
fn never_return() -> ! {
    // Implement this function, don't modiy the fn signatures
    panic!()
}