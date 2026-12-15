pub mod advanced_dictionary;
pub mod audio;
#[path = "../../src/synthesis/dictionary_import.rs"]
pub mod dictionary_import;
pub mod effects;
pub mod engine;
pub mod execution;
pub mod experiments;
pub mod inference;
pub mod instrumental;
mod mixing_options;
pub mod parameters;
pub mod phone_conversion;
pub mod plan;
#[cfg(feature = "synth-profile")]
pub mod profiling;
pub mod render_cache;
pub mod rendered;
#[path = "../../src/synthesis/resource_archive.rs"]
mod resource_archive;
pub mod rocoflex;
pub mod runtime;
pub mod score;
pub mod settings;
pub mod stages;
pub mod unison;
pub mod vocal_modes;
pub mod voice;

pub(crate) mod r1_std;

pub mod instruments;
pub mod ornament;
pub(crate) mod r2_std;
