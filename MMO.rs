fn main() {
    let x: u32 = 5u32;
    let _y: u32 = {
        let x_squared = x*x;
        let x_cube = x_squared * x;

        x_cube + x_squared + x 
    };

    let _z: u32 = {
        2 * x
    };

    println!("x is {:?}", x);
    println!("y is {:?}", _y);
    println!("z is {:?}", _z);
}