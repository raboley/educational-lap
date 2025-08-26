use super::Request;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
pub struct InitializeRequest {
    #[serde(flatten)]
    request: Request,
    params: InitializeRequestParams,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct InitializeRequestParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    client_info: Option<ClientInfo>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct ClientInfo {
    name: String,
    version: String,
}
