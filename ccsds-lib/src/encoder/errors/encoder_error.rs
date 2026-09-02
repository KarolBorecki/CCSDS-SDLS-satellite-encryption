use thiserror::Error;

#[derive(Error, Debug, Clone)]
pub enum TmtfEncoderError {
    #[error("Default error")]
    DefaultErrorToBeRemovedDoNotUse,
}
