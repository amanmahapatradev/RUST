// Diverging functions never return to the caller, So they may used in places where a vslue of any type is expected.
fn main() {
    println!("Success!");
}

fn get_option(tp: u8) -> Option<i32> {
    match tp{
        1 => {
            // TODO
        }
        _ => {
            // TODO
        }
    };
    // Rarther then returning a None , we use a dinerging function instead
    never_return_fn(); 
}
// Implements this function in 3 ways
fn never_return_fn() -> ! {
    // panic!()
    // unimplemented!()
    todo!()
}
