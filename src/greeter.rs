// This is a simple trait for greeting.
// It defines a method `greet` that returns a greeting message as a `String`.
// Implementors of this trait should provide their own version of the `greet` method.

pub trait Greeter {
    fn greet(&self) -> String;

    fn name(&self) -> &str {
        "Unknown"
    }

    fn get_age(&self) -> u32 {
        3000
    }
}
