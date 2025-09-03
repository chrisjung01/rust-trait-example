mod data_repository;
mod local_datasource;
mod remote_datasource;

use local_datasource::LocalStorage;
use remote_datasource::RemoteDatasource;

use crate::data_repository::DataRepository;

fn main() {
    println!("Hello, this is a trait test in Rust!");

    let local_datasource = LocalStorage {
        path: String::from("/data/storage"),
        capacity: 1024,
        data: vec![],
    };

    let remote_datasource = RemoteDatasource {
        url: String::from("https://api.example.com"),
        branch: String::from("main"),
    };

    println!("{}", local_datasource.info());
    println!("{}", remote_datasource.info());

    // Using the generic function
    // print_age_of_entity(&person);
    // print_age_of_entity(&robot);

    // Using the trait bound function
    // loud_hello(&person);
}

/*
fn print_age_of_entity(entity: &impl Greeter) {
    println!("Name: {}", entity.name());
    println!("Age: {}", entity.get_age());
    println!("------------------")
}

fn loud_hello<T: Greeter>(entity: &T) {
    println!("{}", entity.greet().to_uppercase());
}
*/
