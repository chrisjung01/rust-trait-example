use std::fmt::format;

use crate::data_repository::DataRepository;

pub struct LocalStorage {
    pub path: String,
    pub capacity: u32,
}

impl DataRepository for LocalStorage {
    fn save(&self, data: &str) -> bool {
        todo!()
    }

    fn load(&self, id: u32) -> Option<String> {
        todo!()
    }

    fn delete(&self, id: u32) -> bool {
        todo!()
    }

    fn info(&self) -> String {
        format!(
            "This is a local data repository at path: {} and the capacity of:{}",
            self.path, self.capacity
        )
    }
}
