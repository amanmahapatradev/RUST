#[path = "1_floataddition.rs"]
mod ex_1_floataddition;
#[path = "1define.rs"]
mod ex_1define;
#[path = "1integer.rs"]
mod ex_1integer;
#[path = "2integer.rs"]
mod ex_2integer;
#[path = "Array.rs"]
mod array_ex;
#[path = "assert.rs"]
mod assert_ex;
#[path = "BindingandMutability.rs"]
mod binding_and_mutability;
#[path = "FIRST.rs"]
mod first;
#[path = "floatingpoint.rs"]
mod floatingpoint;
#[path = "MAX.rs"]
mod max_ex;
#[path = "mut.rs"]
mod mut_ex;
#[path = "Scope.rs"]
mod scope;
#[path = "showing.rs"]
mod showing;
#[path = "Tuple.rs"]
mod tuple_ex;
#[path = "type.rs"]
mod type_ex;
#[path = "u16.rs"]
mod u16_ex;

/// Runs a practice module and prints a clear section banner before its output.
fn run_program(name: &str, entry: fn()) {
    println!("=== {name} ===");
    entry();
}

fn main() {
    let programs: [(&str, fn()); 16] = [
        ("1_floataddition.rs", ex_1_floataddition::main),
        ("1define.rs", ex_1define::main),
        ("1integer.rs", ex_1integer::main),
        ("2integer.rs", ex_2integer::main),
        ("Array.rs", array_ex::main),
        ("assert.rs", assert_ex::main),
        ("BindingandMutability.rs", binding_and_mutability::main),
        ("FIRST.rs", first::main),
        ("floatingpoint.rs", floatingpoint::main),
        ("MAX.rs", max_ex::main),
        ("mut.rs", mut_ex::main),
        ("Scope.rs", scope::main),
        ("showing.rs", showing::main),
        ("Tuple.rs", tuple_ex::main),
        ("type.rs", type_ex::main),
        ("u16.rs", u16_ex::main),
    ];

    for (name, entry) in programs {
        run_program(name, entry);
    }
}
