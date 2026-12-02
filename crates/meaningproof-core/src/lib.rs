//! MeaningProof verification core.
//!
//! Pure verification logic: no file, network or clock access. Callers supply
//! raw bytes for a semantic contract, a source document and a target document
//! and receive a deterministic [`Report`].
//!
//! Dependency direction: adapters (such as the command-line crate) depend on
//! this crate; this crate depends on no adapter.

mod contract;
mod decimal;
mod error;
mod evaluate;
mod json;
mod outcome;
mod report;
mod verify;

pub use error::{ErrorCode, ErrorInfo};
pub use outcome::Outcome;
pub use report::{ContractRef, Disclosure, ReasonCode, Report, RuleResult, Summary};
pub use verify::{verify, Limits, Options};

/// Identifier of the semantic contract format accepted by this engine.
pub const CONTRACT_FORMAT: &str = "meaningproof.semantic-contract";
/// Contract format version accepted by this engine.
pub const CONTRACT_VERSION: &str = "0.1.0";
/// Identifier of the verification report format produced by this engine.
pub const REPORT_FORMAT: &str = "meaningproof.verification-report";
/// Verification report format version produced by this engine.
pub const REPORT_VERSION: &str = "0.1.0";
/// Version of this engine.
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
