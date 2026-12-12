use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    serialization_benchmark::run(serialization_benchmark::Options::parse()?)
}
