#![feature(test)]
extern crate test;

pub mod rpc;

// Re-export main functions for easy access
pub use rpc::{find_complete_message, handle_message};
