use crate::{EvaluationError, FixtureCatalog, ResourceBudget};
use std::path::{Path, PathBuf};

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
            resource_budget: ResourceBudget::default(),
        }
    }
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
