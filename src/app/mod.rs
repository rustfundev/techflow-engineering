#![allow(dead_code, unused_imports)]
pub mod config;
pub mod state;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Persona loading failed: {0}")]
    PersonaLoad(String),

    #[error("Repository scan failed: {0}")]
    RepoScan(String),

    #[error("LLM error: {0}")]
    Llm(String),

    #[error("Session error: {0}")]
    Session(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Parse error: {0}")]
    Parse(String),

    #[error("State error: {0}")]
    State(String),
}

pub type Result<T> = std::result::Result<T, AppError>;
