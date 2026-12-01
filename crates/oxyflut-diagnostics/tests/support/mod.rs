pub(crate) mod json;
pub(crate) mod validation;

use oxyflut_diagnostics::{ContractViolation, CorrelationRejection, DiagnosticEmitError, OxyError};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::fs;
use std::path::PathBuf;
use std::str::Utf8Error;
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) type TestResult<T = ()> = Result<T, TestFailure>;

#[derive(Debug)]
pub(crate) struct TestFailure(String);

impl TestFailure {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl Display for TestFailure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for TestFailure {}

impl From<std::io::Error> for TestFailure {
    fn from(error: std::io::Error) -> Self {
        Self::new(error.to_string())
    }
}

impl From<Utf8Error> for TestFailure {
    fn from(error: Utf8Error) -> Self {
        Self::new(error.to_string())
    }
}

impl From<OxyError> for TestFailure {
    fn from(error: OxyError) -> Self {
        Self::new(error.to_string())
    }
}

impl From<ContractViolation> for TestFailure {
    fn from(error: ContractViolation) -> Self {
        Self::new(error.to_string())
    }
}

impl From<CorrelationRejection> for TestFailure {
    fn from(error: CorrelationRejection) -> Self {
        Self::new(error.to_string())
    }
}

impl From<DiagnosticEmitError> for TestFailure {
    fn from(error: DiagnosticEmitError) -> Self {
        Self::new(error.to_string())
    }
}

impl From<String> for TestFailure {
    fn from(error: String) -> Self {
        Self::new(error)
    }
}

pub(crate) struct ScratchDirectory {
    path: PathBuf,
}

impl ScratchDirectory {
    pub(crate) fn new(name: &str) -> TestResult<Self> {
        static NEXT_SCRATCH_DIRECTORY: AtomicU64 = AtomicU64::new(1);
        let sequence = NEXT_SCRATCH_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path = scratch_root().join(format!("{name}-{}-{sequence}", std::process::id()));
        fs::create_dir_all(&path)?;
        Ok(Self { path })
    }

    pub(crate) fn path(&self) -> &std::path::Path {
        &self.path
    }
}

impl Drop for ScratchDirectory {
    fn drop(&mut self) {
        let root = scratch_root();
        if self.path != root && self.path.starts_with(&root) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

fn scratch_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("contract-tests")
}
