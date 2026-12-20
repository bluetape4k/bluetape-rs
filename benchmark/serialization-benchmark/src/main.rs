use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    match serialization_benchmark::parse_command()? {
        serialization_benchmark::CommandOptions::Legacy(options) => {
            serialization_benchmark::run(options)
        }
        serialization_benchmark::CommandOptions::ContractSmoke { output_dir } => {
            serialization_benchmark::run_contract_smoke(&output_dir)
        }
    }
}
