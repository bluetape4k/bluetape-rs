//! Apache Fory 평가를 위한 격리된 benchmark harness입니다.
//!
//! 이 crate는 production serializer API나 feature graph에 연결되지 않으며,
//! Issue #115의 평가 결과와 provenance를 재현하기 위한 실행 경계만
//! 제공합니다. canonical fixture와 typed mode 계약, 실제 Fory 1.7.8 API
//! compile probe는 이 crate에서 고정하지만, 지원하지 않는 API나 입증할 수
//! 없는 예산은 성공으로 완화하지 않고 `BLOCKED` 결과로 materialize합니다.
//! 다섯 언어 runner와 전체 cross-language matrix는 후속 평가 단계의 범위입니다.

mod error;
mod fixtures;
mod fory_probe;
mod matrix;
mod modes;
mod output;
mod provenance;
mod runner;

use fory as _;

pub use error::{BudgetViolation, EvaluationError};
pub use fixtures::{
    FixtureCatalog, FixtureSpec, MAX_CANONICAL_SOURCE_BYTES, MAX_FIXTURE_MANIFEST_BYTES,
    TRUSTED_CANONICAL_SOURCE_DIGEST, TRUSTED_FIXTURE_MANIFEST_DIGEST, fnv1a64,
};
pub use fory_probe::{
    BLOCKED_DECODE_BUDGET_UNENFORCED, CacheRecord, CircularNode, CollectionItem, CollectionList,
    DecodeGuardConfiguration, FORY_IDL_DEFERRED_REASON, ForyProbe, MediumCachePayload, NestedChild,
    NumericHeavy, OptionalNullLike, OptionalValue, ProbeError, ProbeStatus, SmallNestedDto,
    UnicodeTextHeavy, XLANG_ROOT_LOGICAL_NAMES, XLANG_SUPPORT_LOGICAL_NAMES, canonical_values,
    circular_reference_probe, decode_budget_status, encoded_payload_sizes, native_fory,
    native_roundtrip, probe_status, registration_freeze_probe, validate_canonical_shape,
    xlang_fory, xlang_roundtrip,
};
pub use matrix::{
    CrossLanguageMatrix, EvidenceInventory, Language, LanguageCapability, MatrixEvidenceRow,
    MatrixMode, MatrixRowStatus, probe_language_capabilities,
};
pub use modes::{
    EvaluationMode, FixtureDirection, MatrixRow, ModeContract, Registration, RegistrationKind,
    RegistryEntry, RegistryManifest, validate_logical_name, validate_namespace,
    validate_registrations,
};
pub use output::{
    BLOCKED_ARTIFACT_STATUS, CSV_HEADER, EvaluationSummary, MeasurementSample, nearest_rank,
    render_blocked_csv, render_blocked_manifest, render_blocked_raw, render_blocked_report,
    render_evaluation_manifest, render_evaluation_raw, render_evaluation_report, render_matrix_csv,
    render_matrix_row,
};
pub use provenance::{ArtifactPaths, MatrixArtifactPaths, RunMetadata};
pub use runner::{BudgetObservation, ResourceBudget};

/// 평가 harness가 고정한 Fory crate 버전입니다.
pub const FORY_VERSION: &str = "1.7.8";
