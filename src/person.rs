use crate::greeter::Greeter;

pub struct Person {
    pub name: String,
}

impl Greeter for Person {
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name)
    }
}
