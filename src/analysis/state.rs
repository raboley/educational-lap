use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;

use log::debug;

use crate::lsp::{
    DefinitionResponse, DefinitionResult, HoverResponse, HoverResult, Response,
    text_document::{Location, Position, Range},
};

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

    pub fn hover(&self, id: usize, uri: String, position: Position) -> HoverResponse {
        let file = self.documents.get(&uri).unwrap();

        HoverResponse {
            response: Response::new(id),
            result: HoverResult {
                contents: format!(
                    "file: {}\nposition: {:#?}\nbytes len: {}\ncharacters: {}",
                    &uri,
                    position,
                    file.len(),
                    file.graphemes(true).count()
                ),
            },
        }
    }
    pub fn definition(&self, id: usize, uri: String, position: Position) -> DefinitionResponse {
        DefinitionResponse {
            response: Response::new(id),
            result: Location {
                uri,
                range: Range {
                    start: Position {
                        line: position.line - 1,
                        character: 0,
                    },
                    end: Position {
                        line: position.line - 1,
                        character: 0,
                    },
                },
            },
        }
    }
}
