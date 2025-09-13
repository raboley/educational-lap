use serde::{Deserialize, Serialize};

use crate::lsp::{Request, Response, text_document::TextDocumentPositionParams};

#[derive(Deserialize, Serialize, Debug)]
pub struct CompletionRequest {
    #[serde(flatten)]
    pub request: Request,
    pub params: CompletionParams,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct CompletionParams {
    #[serde(flatten)]
    pub text_document_position_params: TextDocumentPositionParams,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct CompletionResponse {
    #[serde(flatten)]
    pub response: Response,
    pub result: Vec<CompletionItem>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct CompletionItem {
    pub label: String,
    pub detail: String,
    pub documentation: String,
}
