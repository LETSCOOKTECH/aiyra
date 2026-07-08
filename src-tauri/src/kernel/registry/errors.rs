use thiserror::Error;

#[derive(Debug, Error)]
pub enum RegistryError {
    #[error("Runtime not found: {0}")]
    NotFound(String),
    #[error("Registry is full")]
    CapacityExceeded,
    #[error("Internal registry error: {0}")]
    Internal(String),
}
