use std::time::Duration;

use fory_evaluation::{BudgetObservation, BudgetViolation, EvaluationError, ResourceBudget};

fn assert_violation(observation: BudgetObservation, expected: BudgetViolation) {
    let error = ResourceBudget::default()
        .validate(observation)
        .expect_err("budget boundary should fail");
    assert_eq!(error, EvaluationError::BudgetExceeded(expected));
    assert!(!error.to_string().contains("sentinel-payload"));
    assert!(!format!("{error:?}").contains("sentinel-payload"));
}

#[test]
fn exact_budget_boundaries_pass() {
    let budget = ResourceBudget::default();
    budget
        .validate(BudgetObservation {
            input_bytes: budget.max_input_bytes,
            schema_bytes: budget.max_schema_bytes,
            decoded_bytes: budget.max_decoded_bytes,
            depth: budget.max_depth,
            references: budget.max_references,
            records: budget.max_records,
            process_count: budget.max_runner_processes,
            runner_memory_bytes: budget.max_runner_memory_bytes,
            runner_output_bytes: budget.max_runner_output_bytes,
            temp_bytes: budget.max_temp_bytes,
            wall_time: budget.max_runner_wall_time,
            generation_wall_time: budget.max_generation_wall_time,
            runner_parallelism: budget.runner_parallelism,
        })
        .expect("exact boundaries are allowed");
}

#[test]
fn plus_one_budget_boundaries_follow_precedence() {
    let budget = ResourceBudget::default();
    assert_violation(
        BudgetObservation {
            input_bytes: budget.max_input_bytes + 1,
            schema_bytes: budget.max_schema_bytes + 1,
            ..BudgetObservation::default()
        },
        BudgetViolation::InputBytes,
    );
    assert_violation(
        BudgetObservation {
            schema_bytes: budget.max_schema_bytes + 1,
            decoded_bytes: budget.max_decoded_bytes + 1,
            ..BudgetObservation::default()
        },
        BudgetViolation::SchemaBytes,
    );
    assert_violation(
        BudgetObservation {
            decoded_bytes: budget.max_decoded_bytes + 1,
            depth: budget.max_depth + 1,
            ..BudgetObservation::default()
        },
        BudgetViolation::DecodedBytes,
    );
    assert_violation(
        BudgetObservation {
            depth: budget.max_depth + 1,
            references: budget.max_references + 1,
            ..BudgetObservation::default()
        },
        BudgetViolation::Depth,
    );
    assert_violation(
        BudgetObservation {
            references: budget.max_references + 1,
            records: budget.max_records + 1,
            ..BudgetObservation::default()
        },
        BudgetViolation::References,
    );
    assert_violation(
        BudgetObservation {
            records: budget.max_records + 1,
            process_count: budget.max_runner_processes + 1,
            ..BudgetObservation::default()
        },
        BudgetViolation::Records,
    );
    assert_violation(
        BudgetObservation {
            process_count: budget.max_runner_processes + 1,
            runner_output_bytes: budget.max_runner_output_bytes + 1,
            ..BudgetObservation::default()
        },
        BudgetViolation::ProcessCount,
    );
    assert_violation(
        BudgetObservation {
            runner_memory_bytes: budget.max_runner_memory_bytes + 1,
            ..BudgetObservation::default()
        },
        BudgetViolation::RunnerMemory,
    );
    assert_violation(
        BudgetObservation {
            runner_output_bytes: budget.max_runner_output_bytes + 1,
            temp_bytes: budget.max_temp_bytes + 1,
            ..BudgetObservation::default()
        },
        BudgetViolation::RunnerOutput,
    );
    assert_violation(
        BudgetObservation {
            temp_bytes: budget.max_temp_bytes + 1,
            wall_time: budget.max_runner_wall_time + Duration::from_nanos(1),
            ..BudgetObservation::default()
        },
        BudgetViolation::TempBytes,
    );
    assert_violation(
        BudgetObservation {
            wall_time: budget.max_runner_wall_time + Duration::from_nanos(1),
            ..BudgetObservation::default()
        },
        BudgetViolation::WallTime,
    );
    assert_violation(
        BudgetObservation {
            generation_wall_time: budget.max_generation_wall_time + Duration::from_nanos(1),
            ..BudgetObservation::default()
        },
        BudgetViolation::GenerationWallTime,
    );
    assert_violation(
        BudgetObservation {
            runner_parallelism: budget.runner_parallelism + 1,
            ..BudgetObservation::default()
        },
        BudgetViolation::Parallelism,
    );
}

#[test]
fn observed_runner_budget_checks_only_measured_dimensions() {
    let budget = ResourceBudget {
        max_runner_output_bytes: 8,
        ..ResourceBudget::default()
    };
    let error = budget
        .validate_observed(BudgetObservation {
            runner_output_bytes: 9,
            ..BudgetObservation::default()
        })
        .expect_err("observed output must remain capped");
    assert_eq!(
        error,
        EvaluationError::BudgetExceeded(BudgetViolation::RunnerOutput)
    );

    budget
        .validate_observed(BudgetObservation::default())
        .expect("unobserved decoded dimensions must not be treated as non-zero");

    let budget = ResourceBudget {
        max_temp_bytes: 8,
        ..ResourceBudget::default()
    };
    let error = budget
        .validate_observed(BudgetObservation {
            temp_bytes: 9,
            ..BudgetObservation::default()
        })
        .expect_err("artifact staging bytes must remain capped");
    assert_eq!(
        error,
        EvaluationError::BudgetExceeded(BudgetViolation::TempBytes)
    );
}

#[test]
fn encoded_input_cap_has_exact_and_plus_one_precedence() {
    let budget = ResourceBudget {
        max_input_bytes: 8,
        ..ResourceBudget::default()
    };
    budget
        .validate_input_bytes(8)
        .expect("exact encoded input cap should pass");
    assert_eq!(
        budget.validate_input_bytes(9),
        Err(EvaluationError::BudgetExceeded(BudgetViolation::InputBytes))
    );
}
