//! TechFlow dev team simulator — library crate for testability.
//! The binary target (main.rs) consumes all public items.
//! Items unused in the lib context but used in the binary suppress dead_code.
#![allow(dead_code)]
#![allow(unused_imports)]

pub mod app;
pub mod chat;
pub mod llm;
pub mod persona;
pub mod repo;
pub mod tui;
