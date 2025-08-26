#![feature(test)]
extern crate test;

pub mod lsp;
pub mod rpc;

// Re-export main functions for easy access
pub use rpc::{decode_message, find_complete_message, handle_message};
