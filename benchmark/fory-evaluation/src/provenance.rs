use crate::{EvaluationError, FixtureCatalog, ResourceBudget};
use std::fs;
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
    pub fn from_catalog(catalog: &FixtureCatalog) -> Result<Self, EvaluationError> {
        let timestamp_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| EvaluationError::ProvenanceUnavailable)?
            .as_secs();
        Ok(Self {
            benchmark_version: env!("CARGO_PKG_VERSION").to_owned(),
            fory_version: crate::FORY_VERSION.to_owned(),
            fixture_manifest_version: catalog.manifest_version().to_owned(),
            canonical_source: catalog.source_path().to_owned(),
            canonical_source_digest: catalog.source_digest().to_owned(),
            fixture_manifest_digest: catalog.manifest_digest().to_owned(),
            fixture_count: catalog.fixtures().len(),
            repository_commit: command_output("git", &["rev-parse", "HEAD"])?,
            rustc: command_output("rustc", &["-Vv"])?,
            cargo: command_output("cargo", &["-V"])?,
            platform: format!("{}/{}", std::env::consts::OS, std::env::consts::ARCH),
            cpu_model: cpu_model()?,
            timestamp_unix,
            command: std::env::args()
                .map(|argument| argument.replace('\n', " "))
                .collect::<Vec<_>>()
                .join(" "),
            resource_budget: ResourceBudget::default(),
        })
    }
}

fn command_output(program: &str, arguments: &[&str]) -> Result<String, EvaluationError> {
    Command::new(program)
        .args(arguments)
        .output()
        .map_err(|_| EvaluationError::ProvenanceUnavailable)
        .and_then(|output| {
            if !output.status.success() {
                return Err(EvaluationError::ProvenanceUnavailable);
            }
            let value = String::from_utf8_lossy(&output.stdout)
                .trim()
                .replace('\n', " | ");
            if value.is_empty() {
                return Err(EvaluationError::ProvenanceUnavailable);
            }
            Ok(value)
        })
}

fn cpu_model() -> Result<String, EvaluationError> {
    if cfg!(target_os = "macos") {
        return command_output("sysctl", &["-n", "machdep.cpu.brand_string"]);
    }
    if cfg!(target_os = "linux") {
        let content = fs::read_to_string("/proc/cpuinfo")
            .map_err(|_| EvaluationError::ProvenanceUnavailable)?;
        return content
            .lines()
            .find_map(|line| line.strip_prefix("model name\t: "))
            .or_else(|| {
                content
                    .lines()
                    .find_map(|line| line.strip_prefix("Hardware\t: "))
            })
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .ok_or(EvaluationError::ProvenanceUnavailable);
    }
    command_output("sysctl", &["-n", "hw.model"])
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
        validate_artifact_version(version)?;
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

/// xlang/IDL matrix가 Rust baseline과 섞이지 않도록 분리한 artifact 경로입니다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixArtifactPaths {
    /// generation root입니다.
    pub generation_root: PathBuf,
    /// xlang object matrix CSV입니다.
    pub xlang_csv: PathBuf,
    /// Fory IDL matrix CSV입니다.
    pub idl_csv: PathBuf,
    /// 두 mode의 row와 capability를 함께 설명하는 report입니다.
    pub report: PathBuf,
    /// 600-row matrix manifest입니다.
    pub manifest: PathBuf,
    /// raw matrix provenance입니다.
    pub raw: PathBuf,
    /// canonical metric/non-metric evidence document입니다.
    pub evidence: PathBuf,
}

impl MatrixArtifactPaths {
    /// generation root와 release version으로 분리된 matrix 경로를 구성합니다.
    pub fn for_version(root: impl AsRef<Path>, version: &str) -> Result<Self, EvaluationError> {
        validate_artifact_version(version)?;
        let generation_root = root.as_ref().to_path_buf();
        Ok(Self {
            xlang_csv: generation_root.join(format!("fory-{version}-xlang.csv")),
            idl_csv: generation_root.join(format!("fory-{version}-idl.csv")),
            report: generation_root.join(format!("fory-{version}-xlang-idl.md")),
            manifest: generation_root.join(format!("fory-{version}-xlang-idl.manifest.json")),
            raw: generation_root
                .join("raw")
                .join(format!("fory-{version}-xlang-idl.txt")),
            evidence: generation_root.join("benchmark").join("evidence.json"),
            generation_root,
        })
    }
}

fn validate_artifact_version(version: &str) -> Result<(), EvaluationError> {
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
    Ok(())
}
