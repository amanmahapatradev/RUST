fn main () {
    let x : i32 = 5;

    let p: &i32 = &x;

    println!("The memory address of x is {:p}", p);
}