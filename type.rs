// If we don't exacly assingn a type to a variable, then the compiler will infer one for us.

pub fn main() {
    let x: u32 = 5;
    assert_eq!("u32".to_string(), type_of(&x));

    println!("Success!");
}

// Get the type of given variable./ return a string representation of the type , e.g "u32", "i32", "f32", "f64", "bool", "char", "str", "String", "Vec<T>", etc..

fn type_of<T>(_x: &T) -> String {
    format!("{}", std::any::type_name::<T>()) // "i32"
}