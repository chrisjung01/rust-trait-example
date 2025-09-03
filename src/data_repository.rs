// This is a simple trait for greeting.
// It defines a method `greet` that returns a greeting message as a `String`.
// Implementors of this trait should provide their own version of the `greet` method.

pub trait DataRepository {
    fn save(&mut self, data: &str) -> bool;

    fn load(&self, id: u32) -> Option<String>;

    fn delete(&self, id: u32) -> bool;

    fn info(&self) -> String {
        String::from("This is a data repository.")
    }
}
