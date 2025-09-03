use crate::greeter::Greeter;

pub struct Robot {
    pub name: String,
}

impl Greeter for Robot {
    fn greet(&self) -> String {
        format!("Beep boop, I am {}!", self.name)
    }

    fn name(&self) -> &str {
        &self.name
    }
}
