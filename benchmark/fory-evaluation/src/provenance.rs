use crate::{EvaluationError, FixtureCatalog, ResourceBudget};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// 한 evaluation 실행의 source와 budget provenance입니다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunMetadata {
    /// evaluation harness version입니다.
    pub benchmark_version: String,
    /// Fory crate version입니다.
    pub fory_version: String,
    /// canonical fixture manifest revision입니다.
    pub fixture_manifest_version: String,
    /// canonical source 경로입니다.
    pub canonical_source: String,
    /// canonical TSV source의 독립 digest입니다.
    pub canonical_source_digest: String,
    /// fixture manifest의 독립 digest입니다.
    pub fixture_manifest_digest: String,
    /// fixture cardinality입니다.
    pub fixture_count: usize,
    /// 실행한 repository commit입니다.
    pub repository_commit: String,
    /// Rust compiler 상세 버전입니다.
    pub rustc: String,
    /// Cargo 버전입니다.
    pub cargo: String,
    /// 실행 platform과 architecture입니다.
    pub platform: String,
    /// 실행 CPU 식별자입니다.
    pub cpu_model: String,
    /// 실행 시각의 Unix seconds입니다.
    pub timestamp_unix: u64,
    /// 실제 실행 command입니다.
    pub command: String,
    /// 적용한 고정 resource budget입니다.
    pub resource_budget: ResourceBudget,
}

impl RunMetadata {
    /// fixture catalog에서 deterministic metadata를 만듭니다.
    pub fn from_catalog(catalog: &FixtureCatalog) -> Self {
        Self {
            benchmark_version: env!("CARGO_PKG_VERSION").to_owned(),
            fory_version: crate::FORY_VERSION.to_owned(),
            fixture_manifest_version: catalog.manifest_version().to_owned(),
            canonical_source: catalog.source_path().to_owned(),
            canonical_source_digest: catalog.source_digest().to_owned(),
            fixture_manifest_digest: catalog.manifest_digest().to_owned(),
            fixture_count: catalog.fixtures().len(),
            repository_commit: command_output("git", &["rev-parse", "HEAD"]),
            rustc: command_output("rustc", &["-Vv"]),
            cargo: command_output("cargo", &["-V"]),
            platform: format!("{}/{}", std::env::consts::OS, std::env::consts::ARCH),
            cpu_model: cpu_model(),
            timestamp_unix: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |duration| duration.as_secs()),
            command: std::env::args()
                .map(|argument| argument.replace('\n', " "))
                .collect::<Vec<_>>()
                .join(" "),
            resource_budget: ResourceBudget::default(),
        }
    }
}

fn command_output(program: &str, arguments: &[&str]) -> String {
    Command::new(program)
        .args(arguments)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| {
            String::from_utf8_lossy(&output.stdout)
                .trim()
                .replace('\n', " | ")
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

fn cpu_model() -> String {
    command_output("sysctl", &["-n", "machdep.cpu.brand_string"])
}

/// 결과 writer가 사용하는 generation-root 상대 artifact 경로입니다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactPaths {
    /// 모든 output의 bounded root입니다.
    pub generation_root: PathBuf,
    /// CSV 결과 경로입니다.
    pub csv: PathBuf,
    /// Markdown report 경로입니다.
    pub report: PathBuf,
    /// raw provenance 경로입니다.
    pub raw: PathBuf,
    /// run manifest 경로입니다.
    pub manifest: PathBuf,
}

impl ArtifactPaths {
    /// generation root와 release version으로 deterministic 경로를 구성합니다.
    pub fn for_version(root: impl AsRef<Path>, version: &str) -> Result<Self, EvaluationError> {
        if version.is_empty()
            || version == "."
            || version == ".."
            || version.contains('/')
            || version.contains('\\')
            || !version.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
            })
        {
            return Err(EvaluationError::InvalidArtifactVersion);
        }
        let generation_root = root.as_ref().to_path_buf();
        let stem = format!("fory-{version}-rust");
        Ok(Self {
            csv: generation_root.join(format!("{stem}.csv")),
            report: generation_root.join(format!("{stem}.md")),
            raw: generation_root.join("raw").join(format!("{stem}.txt")),
            manifest: generation_root.join(format!("{stem}.manifest.json")),
            generation_root,
        })
    }
}
