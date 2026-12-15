#[path = "../../../src/synthesis/voice/flat/archive.rs"]
mod archive;
#[path = "../../../src/synthesis/voice/flat/embedding.rs"]
mod embedding;
#[path = "../../../src/synthesis/voice/flat/library.rs"]
mod library;
#[path = "../../../src/synthesis/voice/flat/manifest.rs"]
mod manifest;
#[path = "../../../src/synthesis/voice/flat/registry.rs"]
mod registry;
pub use archive::{FlatArchive, PackageKind};

pub use library::{ImportedFlatVoice, import, inspect_import, remove_import};
pub use manifest::{FlatManifest, FlatStyle, ModelRole, PackageConfig};
pub use registry::{FlatModelRegistry, ModelSource};

use std::path::Path;

use serde::Serialize;

use super::Result;

pub fn is_voice_path(path: &Path) -> bool {
    archive::is_sfpk(path)
}

#[derive(Debug, Serialize)]
pub struct FlatPackage {
    pub manifest: FlatManifest,
    pub config: Option<PackageConfig>,
    pub resources: Vec<String>,
}

impl FlatPackage {
    pub fn inspect(path: &Path) -> Result<Vec<Self>> {
        let mut archive = FlatArchive::open(path)?;
        archive.visit_packages(|_, package| Ok(package))
    }
}
use super::VoiceError;
use crate::synthesis::settings::SynthesisSettings;
use std::path::PathBuf;

pub(super) fn identity(path: &Path) -> Result<String> {
    if is_voice_path(path) {
        Ok(FlatArchive::open(path)?.describe()?.manifest.database_id())
    } else {
        Ok(super::nofs::database_id(path)?.replacen("sv1:", "flat:", 1))
    }
}

pub(super) struct Models {
    registry: FlatModelRegistry,
    path: PathBuf,
}

impl Models {
    pub(super) fn open(path: &Path, settings: &SynthesisSettings) -> Result<Self> {
        let path = path.canonicalize()?;
        let root = settings.package_root().map_err(VoiceError::new)?;
        let mut registry =
            FlatModelRegistry::scan(Some(&root), settings.r2_ai_flat_models.as_deref());
        if !registry.packages.contains_key(&path) {
            registry.scan_voice_dir(
                path.parent()
                    .ok_or_else(|| VoiceError::new("Missing package directory"))?,
            );
        }
        if !registry.packages.contains_key(&path) {
            return Err(VoiceError::new("Cannot index Flat package"));
        }
        Ok(Self { registry, path })
    }
    pub(super) fn read(&self, stage: &str) -> Result<(PathBuf, Vec<u8>)> {
        let role = match stage {
            "duration" => ModelRole::Duration,
            "f0" => ModelRole::F0,
            "timbre" => ModelRole::Acoustic,
            "vocoder" => ModelRole::Vocoder,
            _ => return Err(VoiceError::new("Unknown Flat model stage")),
        };
        let package = &self.registry.packages[&self.path];
        let id = *package
            .manifest
            .model_ids()?
            .get(&role)
            .ok_or_else(|| VoiceError::new(format!("Missing {stage} model ID")))?;
        let member = registry::model_member(id);
        let limit = 128 * 1024 * 1024;
        let mut model = None;
        if package.resources.binary_search(&member).is_ok() {
            model = Some(FlatArchive::open(&self.path)?.read(&member, limit)?);
        } else {
            for source in self.registry.candidates(role, id) {
                let bytes = match source {
                    ModelSource::File { path } => super::flat::read(&path, limit)?,
                    ModelSource::Package { path, member } => {
                        FlatArchive::open(&path)?.read(&member, limit)?
                    }
                };
                if model.as_ref().is_some_and(|m| m != &bytes) {
                    return Err(VoiceError::new(format!(
                        "Conflicting Flat {stage} model {id}"
                    )));
                }
                model = Some(bytes);
            }
        }
        Ok((
            PathBuf::from(member),
            model.ok_or_else(|| VoiceError::new(format!("Missing Flat {stage} model {id}")))?,
        ))
    }
}
