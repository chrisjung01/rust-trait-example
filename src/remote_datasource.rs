use crate::data_repository::DataRepository;

pub struct RemoteDatasource {
    pub url: String,
    pub branch: String,
}

impl DataRepository for RemoteDatasource {
    fn save(&mut self, data: &str) -> bool {
        println!("Saving data to remote: {}", data);
        true
    }

    fn load(&self, id: u32) -> Option<String> {
        println!("Loading data with id: {} from remote", id);
        Some(format!("Data from remote with id: {}", id))
    }

    fn delete(&mut self, id: u32) -> bool {
        println!("Deleting data with id: {} from remote", id);
        true
    }

    fn info(&self) -> String {
        format!(
            "This is a remote data repository at url: {} and the branch of:{}",
            self.url, self.branch
        )
    }
}
