fn main() {
    let _v: () = ();

    // let _v: (i32,i32) = (2,3);
    assert_eq!(_v, implicitly_ret_unit());

    println!("Success!");
}

fn implicitly_ret_unit() {
    println!("I will return a ()");
}

// Don't use this one
// fn explicily_ret_unit() -> () {
//     println!("I will return a ()");
// }