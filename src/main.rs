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

    print_age_of_entity(&person);
    print_age_of_entity(&robot);
}

fn print_age_of_entity(entity: &impl Greeter) {
    println!("Name: {}", entity.name());
    println!("Age: {}", entity.get_age());
    println!("------------------")
}
