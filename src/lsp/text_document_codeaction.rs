use serde::{Deserialize, Serialize};

use crate::lsp::{
    Request, Response,
    text_document::{
        Location, Range, TextDocumentIdentifier, TextDocumentPositionParams, WorkspaceEdit,
    },
};

/*
[2025-09-10T20:19:56Z DEBUG educationallsp::rpc] recieved: {
      "id": 2,
      "jsonrpc": "2.0",
      "method": "textDocument/codeAction",
      "params": {
        "context": {
          "diagnostics": [],
          "triggerKind": 1
        },
        "range": {
          "end": {
            "character": 0,
            "line": 0
          },
          "start": {
            "character": 0,
            "line": 0
          }
        },
        "textDocument": {
          "uri": "file:///Users/russellboley/tmp/hello.md"
        }
      }
    }
*/

#[derive(Deserialize, Serialize, Debug)]
pub struct CodeActionRequest {
    #[serde(flatten)]
    pub request: Request,
    pub params: CodeActionParams,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CodeActionParams {
    pub text_document: TextDocumentIdentifier,
    pub range: Range,
    pub context: CodeActionContext,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CodeActionContext {
    pub diagnostics: Vec<String>,
    pub trigger_kind: Option<usize>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct CodeActionResponse {
    #[serde(flatten)]
    pub response: Response,
    pub result: Vec<CodeAction>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct CodeAction {
    pub title: String,
    pub edit: WorkspaceEdit,
    // pub command: Option<Command>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Command {
    pub title: String,
    pub command: String,
    pub arguments: Vec<String>,
}

impl CodeActionResponse {
    pub fn new(request_id: usize, location: Location) -> Self {
        Self {
            response: Response::new(request_id),
            result: todo!(),
        }
    }
}

#[derive(Deserialize, Serialize, Debug)]
pub struct CodeActionResult {
    pub contents: String,
}
