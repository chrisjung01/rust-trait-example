use crate::data_repository::DataRepository;

pub struct RemoteDatasource {
    pub url: String,
    pub branch: String,
}

impl DataRepository for RemoteDatasource {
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
            "This is a remote data repository at url: {} and the branch of:{}",
            self.url, self.branch
        )
    }
}
