use serde::{Deserialize, Serialize};

use crate::lsp::{Request, Response, text_document::TextDocumentPositionParams};

#[derive(Deserialize, Serialize, Debug)]
pub struct HoverRequest {
    #[serde(flatten)]
    pub request: Request,
    pub params: HoverParams,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct HoverParams {
    #[serde(flatten)]
    pub text_document_position_params: TextDocumentPositionParams,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct HoverResponse {
    #[serde(flatten)]
    pub response: Response,
    pub result: HoverResult,
}

impl HoverResponse {
    pub fn new(request_id: usize) -> Self {
        Self {
            response: Response::new(request_id),
            result: HoverResult {
                contents: "Hello lsp".to_string(),
            },
        }
    }
}

#[derive(Deserialize, Serialize, Debug)]
pub struct HoverResult {
    pub contents: String,
}
