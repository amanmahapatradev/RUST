// Scope is the range within the program for which the item is valid
pub fn main(){
    let x : i32 = 10;
    let y: i32 = 5;
    {
        println!("The value of x and y is {} {}",x,y);
    }
    println!("The value of x and y is {} {}",x,y);
}