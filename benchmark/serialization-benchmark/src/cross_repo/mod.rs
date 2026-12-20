//! #121 benchmark-only cross-repository SerDe runner boundary.

pub mod contract;
pub mod fixtures;

use std::error::Error;
use std::path::Path;

pub(crate) fn run(_output_dir: &Path) -> Result<(), Box<dyn Error>> {
    Err("cross-repository contract runner is not implemented yet".into())
}
