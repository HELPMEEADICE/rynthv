use super::{Extra, GroupRef, Language, Project, Track};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// RV pronunciation overrides travel with the project instead of referencing a
/// machine-specific dictionary file. SVP's `dictionary` field selects the name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PronunciationDictionary {
    // Studio can store languages for which the headless frontend has no lexicon.
    pub language: String,
    pub entries: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub readings: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub xsampa_entries: BTreeSet<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl PronunciationDictionary {
    pub fn new(language: Language) -> Self {
        Self {
            language: language.id().into(),
            entries: BTreeMap::new(),
            readings: BTreeMap::new(),
            xsampa_entries: BTreeSet::new(),
            extra: Extra::new(),
        }
    }

    pub fn language_label(&self) -> &str {
        match Language::parse(&self.language) {
            Some(language) => language.label(),
            None => &self.language,
        }
    }
}

pub fn dictionary_name<'a>(track: &'a Track, reference: &'a GroupRef) -> &'a str {
    reference
        .extra
        .get("dictionary")
        .and_then(serde_json::Value::as_str)
        .filter(|name| !name.is_empty())
        .or_else(|| {
            track
                .main_ref
                .extra
                .get("dictionary")
                .and_then(serde_json::Value::as_str)
        })
        .unwrap_or("")
}

impl Project {
    pub fn dictionary_for(
        &self,
        track: &Track,
        reference: &GroupRef,
    ) -> Option<&PronunciationDictionary> {
        self.dictionaries.get(dictionary_name(track, reference))
    }
}
