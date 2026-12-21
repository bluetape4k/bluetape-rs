use thiserror::Error;

/// 자원 예산을 초과한 정확한 단계를 나타냅니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum BudgetViolation {
    /// 입력 byte 예산 초과입니다.
    #[error("input bytes exceed the configured budget")]
    InputBytes,
    /// schema byte 예산 초과입니다.
    #[error("schema bytes exceed the configured budget")]
    SchemaBytes,
    /// decoded byte 예산 초과입니다.
    #[error("decoded bytes exceed the configured budget")]
    DecodedBytes,
    /// nesting depth 예산 초과입니다.
    #[error("nesting depth exceeds the configured budget")]
    Depth,
    /// reference 수 예산 초과입니다.
    #[error("reference count exceeds the configured budget")]
    References,
    /// record 수 예산 초과입니다.
    #[error("record count exceeds the configured budget")]
    Records,
    /// child process 수 예산 초과입니다.
    #[error("runner process count exceeds the configured budget")]
    ProcessCount,
    /// child resident memory 예산 초과입니다.
    #[error("runner memory exceeds the configured budget")]
    RunnerMemory,
    /// child output byte 예산 초과입니다.
    #[error("runner output bytes exceed the configured budget")]
    RunnerOutput,
    /// temporary storage 예산 초과입니다.
    #[error("temporary bytes exceed the configured budget")]
    TempBytes,
    /// child wall-time 예산 초과입니다.
    #[error("runner wall time exceeds the configured budget")]
    WallTime,
    /// generation 전체 wall-time 예산 초과입니다.
    #[error("generation wall time exceeds the configured budget")]
    GenerationWallTime,
    /// 동시 runner 수 예산 초과입니다.
    #[error("runner parallelism exceeds the configured budget")]
    Parallelism,
}

/// 평가 입력과 checked-in 계약을 검증할 때 사용하는 payload-free 오류입니다.
///
/// 오류에는 canonical payload, 경로, child output 또는 외부 입력을 포함하지
/// 않습니다. 따라서 실패 결과를 로그나 benchmark report에 전달해도 평가
/// fixture의 내용이 오류 문자열로 유출되지 않습니다.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EvaluationError {
    /// canonical TSV header 또는 row 형식이 잘못되었습니다.
    #[error("canonical fixture source is malformed")]
    FixtureSourceMalformed,
    /// fixture manifest CSV 형식이 잘못되었습니다.
    #[error("fixture manifest is malformed")]
    ManifestMalformed,
    /// canonical fixture source가 입력 byte 예산을 초과했습니다.
    #[error("canonical fixture source exceeds the input limit")]
    FixtureSourceTooLarge,
    /// fixture manifest가 입력 byte 예산을 초과했습니다.
    #[error("fixture manifest exceeds the input limit")]
    ManifestTooLarge,
    /// fixture 집합의 cardinality가 계약과 다릅니다.
    #[error("fixture catalog cardinality is invalid")]
    FixtureCatalogCardinality,
    /// 요청한 fixture ID가 allowlist에 없습니다.
    #[error("fixture is unknown")]
    UnknownFixture,
    /// fixture ID가 중복되었습니다.
    #[error("fixture is duplicated")]
    DuplicateFixture,
    /// fixture field가 canonical source와 일치하지 않습니다.
    #[error("fixture field contract is invalid")]
    InvalidFixtureField,
    /// canonical checksum이 일치하지 않습니다.
    #[error("fixture checksum does not match the canonical source")]
    FixtureChecksumMismatch,
    /// checked-in source/manifest digest가 trusted 값과 일치하지 않습니다.
    #[error("fixture source or manifest digest is not trusted")]
    FixtureDigestMismatch,
    /// manifest와 canonical source의 mapping이 어긋났습니다.
    #[error("fixture manifest does not match the canonical source")]
    ManifestMismatch,
    /// registry TOML의 구조가 잘못되었습니다.
    #[error("registry manifest is malformed")]
    RegistryMalformed,
    /// namespace가 허용된 형태가 아닙니다.
    #[error("registry namespace is invalid")]
    InvalidNamespace,
    /// logical type name이 허용된 형태가 아닙니다.
    #[error("registry logical name is invalid")]
    InvalidLogicalName,
    /// registry mapping이 중복되거나 mode 간 충돌합니다.
    #[error("registry mapping collides with another registration")]
    RegistryCollision,
    /// mode 계약과 registration tuple이 어긋났습니다.
    #[error("mode registration is invalid")]
    InvalidModeRegistration,
    /// 입력이 비어 있습니다.
    #[error("evaluation input is empty")]
    EmptyInput,
    /// artifact version이 안전한 단일 path segment가 아닙니다.
    #[error("artifact version is invalid")]
    InvalidArtifactVersion,
    /// 고정 resource budget의 어느 한계를 넘었습니다.
    #[error("evaluation resource budget was exceeded")]
    BudgetExceeded(#[source] BudgetViolation),
    /// 필수 실행 provenance를 수집하지 못했습니다.
    #[error("required evaluation provenance is unavailable")]
    ProvenanceUnavailable,
    /// checked-in cross-language evidence inventory가 잘못되었습니다.
    #[error("cross-language evidence inventory is invalid")]
    EvidenceInventoryInvalid,
}
