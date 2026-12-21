use crate::{BudgetViolation, EvaluationError};
use std::time::Duration;

/// 모든 ingress와 child runner에 적용할 고정 자원 예산입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceBudget {
    /// raw input 최대 byte 수입니다.
    pub max_input_bytes: u64,
    /// decoded output 최대 byte 수입니다.
    pub max_decoded_bytes: u64,
    /// schema 최대 byte 수입니다.
    pub max_schema_bytes: u64,
    /// graph nesting 최대 depth입니다.
    pub max_depth: u64,
    /// reference 최대 개수입니다.
    pub max_references: u64,
    /// record 최대 개수입니다.
    pub max_records: u64,
    /// 단일 child output 최대 byte 수입니다.
    pub max_runner_output_bytes: u64,
    /// temporary storage 최대 byte 수입니다.
    pub max_temp_bytes: u64,
    /// child resident memory 예산입니다.
    pub max_runner_memory_bytes: u64,
    /// 단일 child와 모든 descendant의 process/task 최대 개수입니다.
    pub max_runner_processes: u64,
    /// 단일 child invocation의 wall-time 예산입니다.
    pub max_runner_wall_time: Duration,
    /// 전체 harness generation의 wall-time 예산입니다.
    pub max_generation_wall_time: Duration,
    /// 전체 harness 동시 sandbox 수입니다.
    pub runner_parallelism: u64,
}

impl Default for ResourceBudget {
    fn default() -> Self {
        Self {
            max_input_bytes: 16 * 1024 * 1024,
            max_decoded_bytes: 64 * 1024 * 1024,
            max_schema_bytes: 1024 * 1024,
            max_depth: 64,
            max_references: 100_000,
            max_records: 10_000,
            max_runner_output_bytes: 32 * 1024 * 1024,
            max_temp_bytes: 256 * 1024 * 1024,
            max_runner_memory_bytes: 512 * 1024 * 1024,
            max_runner_processes: 64,
            max_runner_wall_time: Duration::from_secs(30),
            max_generation_wall_time: Duration::from_secs(1_800),
            runner_parallelism: 64,
        }
    }
}

/// 한 ingress에서 관측한 budget 값입니다.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BudgetObservation {
    /// raw input byte 수입니다.
    pub input_bytes: u64,
    /// schema byte 수입니다.
    pub schema_bytes: u64,
    /// decoded byte 수입니다.
    pub decoded_bytes: u64,
    /// graph depth입니다.
    pub depth: u64,
    /// reference 수입니다.
    pub references: u64,
    /// record 수입니다.
    pub records: u64,
    /// child process/task 수입니다.
    pub process_count: u64,
    /// child resident memory byte 수입니다.
    pub runner_memory_bytes: u64,
    /// child output byte 수입니다.
    pub runner_output_bytes: u64,
    /// temporary storage byte 수입니다.
    pub temp_bytes: u64,
    /// child wall-time입니다.
    pub wall_time: Duration,
    /// 전체 harness generation wall-time입니다.
    pub generation_wall_time: Duration,
    /// 동시에 실행된 sandbox 수입니다.
    pub runner_parallelism: u64,
}

impl ResourceBudget {
    /// decode 전에 실제 encoded ingress byte를 cap과 비교합니다.
    pub fn validate_input_bytes(&self, input_bytes: u64) -> Result<(), EvaluationError> {
        if input_bytes > self.max_input_bytes {
            return Err(EvaluationError::BudgetExceeded(BudgetViolation::InputBytes));
        }
        Ok(())
    }

    /// 실제 runner에서 관측 가능한 차원만 검증합니다.
    ///
    /// Fory 1.7.8은 decoded allocation, graph depth/reference count, child
    /// memory와 temp storage를 public API로 노출하지 않습니다. 이 메서드는
    /// 그 값을 `0`으로 위장하지 않고, ingress/output/time/parallelism처럼
    /// 실제로 측정한 값만 cap에 연결합니다. 미관측 차원은 호출자가 별도의
    /// `BLOCKED_DECODE_BUDGET_UNENFORCED` 상태로 보존해야 합니다.
    pub fn validate_observed(&self, observation: BudgetObservation) -> Result<(), EvaluationError> {
        if observation.input_bytes > self.max_input_bytes {
            return Err(EvaluationError::BudgetExceeded(BudgetViolation::InputBytes));
        }
        if observation.runner_output_bytes > self.max_runner_output_bytes {
            return Err(EvaluationError::BudgetExceeded(
                BudgetViolation::RunnerOutput,
            ));
        }
        if observation.temp_bytes > self.max_temp_bytes {
            return Err(EvaluationError::BudgetExceeded(BudgetViolation::TempBytes));
        }
        if observation.wall_time > self.max_runner_wall_time {
            return Err(EvaluationError::BudgetExceeded(BudgetViolation::WallTime));
        }
        if observation.generation_wall_time > self.max_generation_wall_time {
            return Err(EvaluationError::BudgetExceeded(
                BudgetViolation::GenerationWallTime,
            ));
        }
        if observation.runner_parallelism > self.runner_parallelism {
            return Err(EvaluationError::BudgetExceeded(
                BudgetViolation::Parallelism,
            ));
        }
        Ok(())
    }

    /// 승인된 precedence 순서로 관측치를 검증합니다.
    pub fn validate(&self, observation: BudgetObservation) -> Result<(), EvaluationError> {
        if observation.input_bytes > self.max_input_bytes {
            return Err(EvaluationError::BudgetExceeded(BudgetViolation::InputBytes));
        }
        if observation.schema_bytes > self.max_schema_bytes {
            return Err(EvaluationError::BudgetExceeded(
                BudgetViolation::SchemaBytes,
            ));
        }
        if observation.decoded_bytes > self.max_decoded_bytes {
            return Err(EvaluationError::BudgetExceeded(
                BudgetViolation::DecodedBytes,
            ));
        }
        if observation.depth > self.max_depth {
            return Err(EvaluationError::BudgetExceeded(BudgetViolation::Depth));
        }
        if observation.references > self.max_references {
            return Err(EvaluationError::BudgetExceeded(BudgetViolation::References));
        }
        if observation.records > self.max_records {
            return Err(EvaluationError::BudgetExceeded(BudgetViolation::Records));
        }
        if observation.process_count > self.max_runner_processes {
            return Err(EvaluationError::BudgetExceeded(
                BudgetViolation::ProcessCount,
            ));
        }
        if observation.runner_memory_bytes > self.max_runner_memory_bytes {
            return Err(EvaluationError::BudgetExceeded(
                BudgetViolation::RunnerMemory,
            ));
        }
        if observation.runner_output_bytes > self.max_runner_output_bytes {
            return Err(EvaluationError::BudgetExceeded(
                BudgetViolation::RunnerOutput,
            ));
        }
        if observation.temp_bytes > self.max_temp_bytes {
            return Err(EvaluationError::BudgetExceeded(BudgetViolation::TempBytes));
        }
        if observation.wall_time > self.max_runner_wall_time {
            return Err(EvaluationError::BudgetExceeded(BudgetViolation::WallTime));
        }
        if observation.generation_wall_time > self.max_generation_wall_time {
            return Err(EvaluationError::BudgetExceeded(
                BudgetViolation::GenerationWallTime,
            ));
        }
        if observation.runner_parallelism > self.runner_parallelism {
            return Err(EvaluationError::BudgetExceeded(
                BudgetViolation::Parallelism,
            ));
        }
        Ok(())
    }
}
