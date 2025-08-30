use std::collections::HashMap;

use log::debug;

pub struct State {
    /// Map of file names to contents of those files.
    documents: HashMap<String, String>,
}

impl State {
    pub fn new() -> Self {
        return Self {
            documents: HashMap::new(),
        };
    }

    pub fn open_document(&mut self, uri: String, text: String) {
        debug!("Inserting file: {} with contents: \n{}", uri, text);
        self.documents.entry(uri).or_insert(text);
    }

    pub fn update_document(&mut self, uri: String, text: String) {
        debug!("Updating content for file: {} to: \n{}", uri, text);
        self.documents
            .entry(uri)
            .and_modify(|doc| *doc = text.clone())
            .or_insert(text);
    }
}
