#![allow(dead_code, unused_imports)]
use clap::Parser;

/// Command-line configuration for the simulator.
#[derive(Parser, Debug, Clone)]
#[command(name = "techflow-simulator", about = "Interactive dev team simulator")]
pub struct Config {
    /// Absolute path to the target repository to analyse.
    #[arg(long, short = 'r', value_name = "PATH")]
    pub repo: String,

    /// Directory containing persona markdown files (default: ./personas).
    #[arg(long, value_name = "DIR", default_value = "personas")]
    pub personas_dir: String,

    /// OpenRouter API key (can also be set via OPENROUTER_API_KEY env var).
    #[arg(long, env = "OPENROUTER_API_KEY", value_name = "KEY")]
    pub api_key: String,

    /// LLM model identifier to use for all personas.
    #[arg(
        long,
        default_value = "anthropic/claude-3.5-haiku",
        value_name = "MODEL"
    )]
    pub model: String,

    /// Maximum retry attempts for transient LLM failures.
    #[arg(long, default_value_t = 3)]
    pub max_retries: u32,

    /// Timeout in seconds for each LLM call.
    #[arg(long, default_value_t = 60)]
    pub llm_timeout_secs: u64,
}

impl Config {
    pub fn parse_args() -> Self {
        Config::parse()
    }
}
