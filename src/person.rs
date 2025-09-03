use crate::greeter::Greeter;

pub struct Person {
    pub name: String,
    pub age: u32,
}

impl Greeter for Person {
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name)
    }

    fn get_age(&self) -> u32 {
        self.age
    }

    fn name(&self) -> &str {
        &self.name
    }
}
