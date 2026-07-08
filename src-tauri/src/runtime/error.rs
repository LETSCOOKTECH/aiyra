use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Serialize, Deserialize)]
pub enum AiyraError {
    #[error("Workspace Error: {0}")]
    Workspace(String),

    #[error("Database Error: {0}")]
    Database(String),

    #[error("Config Error: {0}")]
    Config(String),

    #[error("I/O Error: {0}")]
    Io(String),

    #[error("System Error: {0}")]
    System(String),
}

// Convert std::io::Error to AiyraError::Io
impl From<std::io::Error> for AiyraError {
    fn from(err: std::io::Error) -> Self {
        AiyraError::Io(err.to_string())
    }
}

// Convert sqlx::Error to AiyraError::Database
impl From<sqlx::Error> for AiyraError {
    fn from(err: sqlx::Error) -> Self {
        AiyraError::Database(err.to_string())
    }
}

// Convert anyhow::Error to AiyraError::System
impl From<anyhow::Error> for AiyraError {
    fn from(err: anyhow::Error) -> Self {
        AiyraError::System(err.to_string())
    }
}
