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
