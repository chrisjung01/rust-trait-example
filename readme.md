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
}```


And here is an example of how to implement the trait for a struct.
The `impl DataRepository for LocalStorage` block provides concrete implementations for each method defined in the `DataRepository` trait.

```rust

use crate::data_repository::DataRepository;

pub struct LocalStorage {
    pub path: String,
    pub capacity: u32,
    pub data: Vec<String>,
}

impl DataRepository for LocalStorage {
    fn save(&mut self, data: &str) -> bool {
        self.data.push(data.to_string());
        true
    }

    fn load(&self, id: u32) -> Option<String> {
        if (id as usize) < self.data.len() {
            Some(self.data[id as usize].clone())
        } else {
            None
        }
    }

    fn delete(&mut self, id: u32) -> bool {
        if (id as usize) < self.data.len() {
            // In a real implementation, you would remove the item from storage.
            // Here we just simulate the deletion.
            self.data[id as usize].clear();
            println!("Data with id: {} deleted.", id);
            true
        } else {
            false
        }
    }

    fn info(&self) -> String {
        format!(
            "This is a local data repository at path: {} and the capacity of:{}",
            self.path, self.capacity
        )
    }
}

```

So inside of the `main.rs` file we can use the trait and the struct like this:

```rust
    // build the datasource 
    let remote_datasource = RemoteDatasource {
        url: String::from("https://api.example.com"),
        branch: String::from("main"),
    };


    // Build a function that implement the entity as `&impl DataRepository`
    // so you can input the trait here.
    fn print_information(entity: &impl DataRepository) {
      println!("Information: {}", entity.info());
    }
```
