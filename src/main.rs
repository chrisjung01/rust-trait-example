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
    };
    let robot = Robot {
        name: String::from("R2-D2"),
    };
    println!("{}", person.greet());
    println!("{}", robot.greet());
}
