use super::{Request, Response};
use serde::{Deserialize, Serialize};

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
pub struct ServerCapabilities {}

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
                capabilities: ServerCapabilities {},
                server_info: ServerInfo {
                    name: "educationallsp".to_string(),
                    version: "0.0.0.0.0-beta1-final".to_string(),
                },
            },
        }
    }
}
