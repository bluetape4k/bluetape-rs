//! Apache Fory 평가를 위한 격리된 benchmark harness입니다.
//!
//! 이 crate는 production serializer API나 feature graph에 연결되지 않으며,
//! Issue #115의 평가 결과와 provenance를 재현하기 위한 실행 경계만
//! 제공합니다. 지원하지 않는 API나 입증할 수 없는 예산은 성공으로
//! 완화하지 않고 후속 runner에서 `BLOCKED` 결과로 materialize해야 합니다.
//! 실제 fixture와 runner 계약은 후속 구현 단계에서 추가합니다.

mod error;
mod fixtures;
mod modes;
mod output;
mod provenance;
mod runner;

use fory as _;

pub use error::{BudgetViolation, EvaluationError};
pub use fixtures::{FixtureCatalog, FixtureSpec, fnv1a64};
pub use modes::{
    EvaluationMode, FixtureDirection, MatrixRow, ModeContract, Registration, RegistrationKind,
    RegistryEntry, RegistryManifest, validate_logical_name, validate_namespace,
    validate_registrations,
};
pub use output::{CSV_HEADER, render_matrix_row};
pub use provenance::{ArtifactPaths, RunMetadata};
pub use runner::{BudgetObservation, ResourceBudget};

/// 평가 harness가 고정한 Fory crate 버전입니다.
pub const FORY_VERSION: &str = "1.7.8";
