// This is a simple trait for greeting.
// It defines a method `greet` that returns a greeting message as a `String`.
// Implementors of this trait should provide their own version of the `greet` method.

pub trait DataRepository {
    /// Saves the given data to the repository.
    ///
    /// Returns `true` if the operation was successful, or `false` if it failed.
    /// The implementation may perform validation or transformation before saving.
    fn save(&mut self, data: &str) -> bool;

    /// Loads data from the repository by its identifier.
    ///
    /// Returns `Some(String)` containing the data if it exists, or `None` if not found.
    /// The identifier is typically a unique key or index.
    fn load(&self, id: u32) -> Option<String>;

    /// Deletes data from the repository by its identifier.
    ///
    /// Returns `true` if the operation was successful, or `false` if the data was not found.
    fn delete(&mut self, id: u32) -> bool;

    /// Provides information about the repository.
    ///
    /// Returns a string describing the repository, such as its type or status.
    /// This default implementation returns a generic description.
    fn info(&self) -> String {
        String::from("This is a data repository.")
    }
}
