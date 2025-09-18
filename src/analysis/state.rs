use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;

use log::debug;

use crate::lsp::{
    CodeAction, CodeActionResponse, CompletionItem, CompletionResponse, DefinitionResponse,
    Diagnostics, HoverResponse, HoverResult, Response,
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

    pub fn open_document(&mut self, uri: String, text: String) -> Vec<Diagnostics> {
        debug!("Inserting file: {} with contents: \n{}", uri, text);
        self.documents.entry(uri).or_insert(text.clone());

        get_diagnostics_for_file(text)
    }

    pub fn update_document(&mut self, uri: String, text: String) -> Vec<Diagnostics> {
        debug!("Updating content for file: {} to: \n{}", uri, text);
        self.documents
            .entry(uri)
            .and_modify(|doc| *doc = text.clone())
            .or_insert(text.clone());

        get_diagnostics_for_file(text)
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

    pub fn completion(&self, id: usize, _uri: String) -> CompletionResponse {
        let mut items: Vec<CompletionItem> = Vec::new();

        // ask your status analysis tools to figure out completion.
        items.push(CompletionItem {
            label: "Neovim (BTW)".to_string(),
            detail: "Very cool editor".to_string(),
            documentation: "Don't forget to like and subscribe to streamers using it".to_string(),
        });

        CompletionResponse {
            response: Response::new(id),
            result: items,
        }
    }
}

pub fn get_diagnostics_for_file(text: String) -> Vec<Diagnostics> {
    let mut diagnostics: Vec<Diagnostics> = Vec::new();

    for (i, line) in text.lines().enumerate() {
        match find_first_grapheme_position(line, "VS Code") {
            Some((start, end)) => diagnostics.push(Diagnostics {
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
                severity: 1,
                source: "Common Sense".to_string(),
                message: "Please make sure we use good language in this video".to_owned(),
            }),
            None => (),
        }
        match find_first_grapheme_position(line, "Neovim") {
            Some((start, end)) => diagnostics.push(Diagnostics {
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
                severity: 4,
                source: "Common Sense".to_string(),
                message: "Great Choice :)".to_owned(),
            }),
            None => (),
        }
    }

    diagnostics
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
    use super::*;

    #[test]
    fn find_grapheme_position_vs_code_simple() {
        let line = "I love using VS Code for development";
        let result = find_first_grapheme_position(line, "VS Code");

        assert_eq!(result, Some((13, 20)));
    }

    #[test]
    fn find_graphmeme_position_special_characters() {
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

    #[test]
    fn find_grapheme_position_no_match() {
        let line = "I love using Neovim for development";
        let result = find_first_grapheme_position(line, "VS Code");

        assert_eq!(result, None);
    }

    #[test]
    fn code_action_generation() {
        let mut state = State::new();
        state.open_document(
            "file:///test.md".to_string(),
            "I love using VS Code for development".to_string(),
        );

        let response = state.code_action(1, "file:///test.md".to_string());

        assert_eq!(response.result.len(), 2);

        // Test first action (Replace with Neovim)
        let first_action = &response.result[0];
        assert_eq!(first_action.title, "Replace VS C*de with a superior editor");

        let changes = &first_action.edit.changes;
        assert!(changes.contains_key("file:///test.md"));

        let edits = &changes["file:///test.md"];
        assert_eq!(edits.len(), 1);
        assert_eq!(edits[0].new_text, "Neovim");
        assert_eq!(edits[0].range.start.character, 13);
        assert_eq!(edits[0].range.end.character, 20);

        // Test second action (Censor)
        let second_action = &response.result[1];
        assert_eq!(second_action.title, "Censor to VS C*de");
        assert_eq!(
            second_action.edit.changes["file:///test.md"][0].new_text,
            "VS C*de"
        );
    }

    #[test]
    fn code_action_no_vs_code() {
        let mut state = State::new();
        state.open_document(
            "file:///test.md".to_string(),
            "I love using Neovim for development".to_string(),
        );

        let response = state.code_action(1, "file:///test.md".to_string());

        // Should return empty array since no "VS Code" to replace
        assert_eq!(response.result.len(), 0);
    }

    #[test]
    fn code_action_multiple_occurrences() {
        let mut state = State::new();
        state.open_document(
            "file:///test.md".to_string(),
            "VS Code is great, but VS Code has issues".to_string(),
        );

        let response = state.code_action(1, "file:///test.md".to_string());

        // Should find 2 actions for the first occurrence only
        assert_eq!(response.result.len(), 2);

        // Should target the first occurrence (character 0-7)
        let first_action = &response.result[0];
        assert_eq!(
            first_action.edit.changes["file:///test.md"][0]
                .range
                .start
                .character,
            0
        );
        assert_eq!(
            first_action.edit.changes["file:///test.md"][0]
                .range
                .end
                .character,
            7
        );
    }
}
