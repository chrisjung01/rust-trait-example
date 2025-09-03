mod greeter;
mod person;
mod robot;

use person::Person;
use robot::Robot;

use crate::greeter::Greeter;

fn main() {
    println!("Hello, world!");

    let person = Person {
        name: String::from("Alice"),
        age: 28,
    };
    let robot = Robot {
        name: String::from("R2-D2"),
    };
    println!("{}", person.greet());
    println!("{}", robot.greet());

    // Using the generic function
    print_age_of_entity(&person);
    print_age_of_entity(&robot);

    // Using the trait bound function
    loud_hello(&person);
}

fn print_age_of_entity(entity: &impl Greeter) {
    println!("Name: {}", entity.name());
    println!("Age: {}", entity.get_age());
    println!("------------------")
}

fn loud_hello<T: Greeter>(entity: &T) {
    println!("{}", entity.greet().to_uppercase());
}
