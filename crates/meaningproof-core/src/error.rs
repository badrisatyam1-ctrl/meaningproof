use serde::Serialize;

/// Stable machine-readable codes for failures that prevent verification.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    InputTooLarge,
    InvalidEncoding,
    InvalidJson,
    DuplicateKey,
    NestingTooDeep,
    UnsupportedNumber,
    InvalidContract,
    UnsupportedContractVersion,
}

/// Which input an error refers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InputRole {
    Contract,
    Source,
    Target,
}

/// Error that stops verification and yields an `ERROR` outcome.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ErrorInfo {
    pub code: ErrorCode,
    pub input: InputRole,
    /// Fixed, data-free description.
    pub message: String,
    /// Description that may contain input-derived text. Only present when the
    /// report discloses values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl ErrorInfo {
    pub(crate) fn new(code: ErrorCode, input: InputRole, message: impl Into<String>) -> Self {
        Self {
            code,
            input,
            message: message.into(),
            detail: None,
        }
    }

    pub(crate) fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}
