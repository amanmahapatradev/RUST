// Partial move -> When the destructuring of a single variable,both by-move and by-reference pattern bindings can be used at the same time.Doing this will result in a patial move of the variable, which means that parts of the variable will be moved while other parts stay. In such a case, the parent variable can not be used afterwords as a whole, however the parts that are only referenced (and not moved) can still be used.

fn main () {
    #[derive(Debug)]
    struct Person {
        name: String,
        age: Box<u8>,
    }

    let person: Person = Person {
        name: String::from("Alice"),
        age: Box::new(20),
    };

    //  `name` is moves out of person, but `age` is referenced.
    let Person { name , ref age } = person;
    println!("This Person's name is {}", name );
    println!("This person's age is {}", age );

    // Error! borrow of partially moved value: `person` partial move occurs
    // println!("This person struct is {:?}", person);

    // `person` cann't be used but `person.age` can e used as it is not moved
    println!("This person's age from person structure is {}", person.age);
}