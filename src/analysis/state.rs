use std::{collections::HashMap, ops::Index};
use unicode_segmentation::UnicodeSegmentation;

use log::debug;

use crate::lsp::{
    CodeAction, CodeActionResponse, DefinitionResponse, DefinitionResult, HoverResponse,
    HoverResult, Response,
    text_document::{Location, Position, Range, TextEdit, WorkspaceEdit},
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

    pub fn code_action(&self, id: usize, uri: String) -> CodeActionResponse {
        let text = self.documents.get(&uri).unwrap();
        let mut actions: Vec<CodeAction> = Vec::new();

        // read the lines in the text
        let target = "VS Code";

        for (i, line) in text.lines().enumerate() {
            if let Some((start, end)) = find_first_grapheme_position(line, target) {
                // Add action for the rename quick action
                let replace_edit = TextEdit {
                    range: Range {
                        start: Position {
                            line: i,
                            character: start,
                        },
                        end: Position {
                            line: i,
                            character: end,
                        },
                    },
                    new_text: "Neovim".to_string(),
                };

                let mut replace_changes: HashMap<String, Vec<TextEdit>> = HashMap::new();
                replace_changes
                    .entry(uri.clone())
                    .or_insert(Vec::new())
                    .push(replace_edit);

                actions.push(CodeAction {
                    title: "Replace VS C*de with a superior editor".to_string(),
                    edit: WorkspaceEdit {
                        changes: replace_changes,
                    },
                    // command: None,
                });

                // Add action for the censor action
                let censor_edit = TextEdit {
                    range: Range {
                        start: Position {
                            line: i,
                            character: start,
                        },
                        end: Position {
                            line: i,
                            character: end,
                        },
                    },
                    new_text: "VS C*de".to_string(),
                };

                let mut censor_changes: HashMap<String, Vec<TextEdit>> = HashMap::new();
                censor_changes
                    .entry(uri.clone())
                    .or_insert(Vec::new())
                    .push(censor_edit);

                actions.push(CodeAction {
                    title: "Censor to VS C*de".to_string(),
                    edit: WorkspaceEdit {
                        changes: censor_changes,
                    },
                    // command: None,
                })
            }
        }

        CodeActionResponse {
            response: Response::new(id),
            result: actions,
        }
    }
}

/// Returns an Option of (start, end) for the index of the grapheme clusters (e.g. characters not bytes)
/// for the first occurance of the target string being searched for. Returns None when it is not present.
pub fn find_first_grapheme_position(line: &str, target: &str) -> Option<(usize, usize)> {
    let graphemes: Vec<&str> = line.graphemes(true).collect();
    let target_graphemes: Vec<&str> = target.graphemes(true).collect();

    if graphemes.is_empty() || target_graphemes.len() > graphemes.len() {
        return None;
    }

    for start in 0..=graphemes.len().saturating_sub(target_graphemes.len()) {
        if graphemes[start..start + target_graphemes.len()] == target_graphemes {
            let end = start + target_graphemes.len();
            debug!(
                "found grapheme target {} at start {} and end {} in line {}",
                target, start, end, line
            );
            return Some((start, end));
        }
    }
    None
}

#[cfg(test)]
mod test {
    use crate::state::find_first_grapheme_position;

    #[test]
    fn find_graphmemes_position_test() {
        let line = "I lनमस्ते VS Code for development";
        let (start, end) = find_first_grapheme_position(line, "VS Code")
            .expect("Expected some for range start but got none");
        assert_eq!(7, start);
        assert_eq!(14, end);
    }

    #[test]
    fn find_graphmemes_position_empty_string_test() {
        let line = "";
        let actual = find_first_grapheme_position(line, "VS Code");

        assert_eq!(None, actual);
    }

    #[test]
    fn find_graphmemes_position_short_string_test() {
        let line = "short";
        let actual = find_first_grapheme_position(line, "VS Code");

        assert_eq!(None, actual);
    }
}
