use serde::{Deserialize, Serialize};

use crate::lsp::{
    Request, Response,
    text_document::{Location, TextDocumentPositionParams},
};

#[derive(Deserialize, Serialize, Debug)]
pub struct DefinitionRequest {
    #[serde(flatten)]
    pub request: Request,
    pub params: DefinitionParams,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct DefinitionParams {
    #[serde(flatten)]
    pub text_document_position_params: TextDocumentPositionParams,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct DefinitionResponse {
    #[serde(flatten)]
    pub response: Response,
    pub result: Location,
}

impl DefinitionResponse {
    pub fn new(request_id: usize, location: Location) -> Self {
        Self {
            response: Response::new(request_id),
            result: location,
        }
    }
}

#[derive(Deserialize, Serialize, Debug)]
pub struct DefinitionResult {
    pub contents: String,
}
