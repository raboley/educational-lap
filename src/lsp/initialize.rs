use std::collections::HashMap;

use super::{Request, Response};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_repr::{Deserialize_repr, Serialize_repr};

#[derive(Deserialize, Serialize, Debug)]
pub struct InitializeRequest {
    #[serde(flatten)]
    pub request: Request,
    pub params: InitializeRequestParams,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InitializeRequestParams {
    pub client_info: Option<ClientInfo>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct ClientInfo {
    pub name: String,
    pub version: Option<String>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct InitializeResponse {
    #[serde(flatten)]
    pub response: Response,
    pub result: InitializeResult,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InitializeResult {
    pub capabilities: ServerCapabilities,
    pub server_info: ServerInfo,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ServerCapabilities {
    text_document_sync: TextDocumentSyncPreference,
    hover_provider: bool,
    definition_provider: bool,
    code_action_provider: bool,
    completion_provider: HashMap<String, Value>,
}

#[derive(Serialize_repr, Deserialize_repr, Debug)]
#[repr(u8)]
pub enum TextDocumentSyncPreference {
    Ignore = 0,
    FullFiles = 1,
    IncrementalChanges = 2,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct ServerInfo {
    pub name: String,
    pub version: String,
}

impl InitializeResponse {
    pub fn new(id: usize) -> Self {
        InitializeResponse {
            response: Response::new(id),
            result: InitializeResult {
                capabilities: ServerCapabilities {
                    text_document_sync: TextDocumentSyncPreference::FullFiles,
                    hover_provider: true,
                    definition_provider: true,
                    code_action_provider: true,
                    completion_provider: HashMap::new(),
                },
                server_info: ServerInfo {
                    name: "educationallsp".to_string(),
                    version: "0.0.0.0.0-beta1-final".to_string(),
                },
            },
        }
    }
}
