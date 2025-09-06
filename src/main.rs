mod data_repository;
mod local_datasource;
mod remote_datasource;

use local_datasource::LocalStorage;
use remote_datasource::RemoteDatasource;

use crate::data_repository::DataRepository;

fn main() {
    // Just print some hello message
    println!("Hello, this is a trait test in Rust!");

    // Creating instances of LocalStorage and RemoteDatasource
    let mut local_datasource = LocalStorage {
        path: String::from("/data/storage"),
        capacity: 1024,
        data: vec![],
    };

    let remote_datasource = RemoteDatasource {
        url: String::from("https://api.example.com"),
        branch: String::from("main"),
    };

    // Using the trait bound function
    print_information(&local_datasource);
    // output :
    // Information: This is a local data repository at path: /data/storage and the capacity of:1024

    print_information(&remote_datasource);
    // output :
    // Information: This is a remote data repository at url: https://api.example.com and the branch of:main

    // saving data to local storage
    // Using the trait bound function
    load_data(&local_datasource, 0);
    // output :
    // No data found with id: 0

    save_data(&mut local_datasource, "New Data item");
    // output :
    // Data saved successfully.

    load_data(&local_datasource, 0);
    // output :
    // Loaded data: New Data item
}

// Alternative syntax using:
// println!("{}", local_datasource.info());
// println!("{}", remote_datasource.info());
fn print_information(entity: &impl DataRepository) {
    println!("Information: {}", entity.info());
}

fn load_data(reopsitory: &impl DataRepository, id: u32) {
    if let Some(data) = reopsitory.load(id) {
        println!("Loaded data: {}", data);
    } else {
        println!("No data found with id: {}", id);
    }
}

fn save_data(reopsitory: &mut impl DataRepository, data: &str) {
    if reopsitory.save(data) {
        println!("Data saved successfully.");
        println!("Current data: {:?}", reopsitory.load(0));
    } else {
        println!("Failed to save data.");
    }
}
