use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
struct Request {
    rpc: String,
    id: usize,
    method: String,
    //  Some params here
}

#[derive(Deserialize, Serialize)]
struct Response {
    #[serde(rename = "jsonrpc")]
    rpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<usize>,
    // some result or some error
}

#[derive(Deserialize, Serialize)]
struct Notification {
    #[serde(rename = "jsonrpc")]
    rpc: String,
    method: String,
}
