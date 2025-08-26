use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
pub struct Request {
    #[serde(rename = "jsonrpc")]
    pub rpc: String,
    pub id: usize,
    pub method: String,
    //  Some params here
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Response {
    #[serde(rename = "jsonrpc")]
    pub rpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<usize>,
    // some result or some error
}

impl Response {
    pub fn new(id: usize) -> Self {
        Self {
            rpc: "2.0".to_string(),
            id: Some(id),
        }
    }
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Notification {
    #[serde(rename = "jsonrpc")]
    pub rpc: String,
    pub method: String,
}
