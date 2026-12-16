//! Apache Fory 평가를 위한 격리된 benchmark harness입니다.
//!
//! 이 crate는 production serializer API나 feature graph에 연결되지 않으며,
//! Issue #115의 평가 결과와 provenance를 재현하기 위한 실행 경계만
//! 제공합니다. 실제 fixture와 runner 계약은 후속 구현 단계에서 추가합니다.

use fory as _;

/// 평가 harness가 고정한 Fory crate 버전입니다.
pub const FORY_VERSION: &str = "1.7.8";
