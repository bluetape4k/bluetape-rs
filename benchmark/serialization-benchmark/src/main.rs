use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    match serialization_benchmark::parse_command()? {
        serialization_benchmark::CommandOptions::Legacy(options) => {
            serialization_benchmark::run(options)
        }
        serialization_benchmark::CommandOptions::ContractSmoke { output_dir } => {
            serialization_benchmark::run_contract_smoke(&output_dir)
        }
        serialization_benchmark::CommandOptions::ContractWorker {
            mapping,
            repetition_index,
            output_dir,
            comparison_batch_id,
        } => serialization_benchmark::run_contract_worker(
            &mapping,
            repetition_index,
            &output_dir,
            &comparison_batch_id,
        ),
    }
}
