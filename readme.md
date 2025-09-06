# Trait Examples

This repository contains example code of using traits in Rust.

Traits are a powerful feature in Rust that allow you to define shared behavior across different types.

This is a basic example for better understanding, how to use traits in Rust.

## Example 1: Basic Trait Implementation

Define a trait and add some methods to it.
The info method has a default implementation.
So we don´t need to override it in the implementation.
We can use the default implementation for each struct that implements the trait.

```rust
// Define a trait named `DataRepository`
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
´´´
