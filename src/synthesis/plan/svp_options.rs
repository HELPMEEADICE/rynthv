//! SVP fields that do not participate in inference. Filter copies only, so saving
//! the project retains the original editor state, references and export settings.
use crate::model::Extra;
use serde_json::Value;

pub(super) fn render_extensions(config: &Extra) -> Extra {
    let mut output_options = synthesis_extensions(config);
    for key in [
        "destination",
        "audioFormat",
        "filename",
        "exportMixDown",
        "exportPitch",
        "bitDepth",
        "sampleRate",
        "numChannels",
        "aspirationFormat",
        "bypassPan",
        "bypassGain",
        "bypassEffects",
    ] {
        output_options.remove(key);
    }
    output_options
}

pub(super) fn track_extensions(extra: &Extra) -> Extra {
    let mut track_options = synthesis_extensions(extra);

    track_options.remove("renderEnabled");
    track_options
}

pub(super) fn synthesis_extensions(extra: &Extra) -> Extra {
    extra
        .iter()
        .filter(|(key, _)| key.as_str() != "scriptData")
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

pub(super) fn group_extensions(extra: &Extra) -> Extra {
    let mut options = synthesis_extensions(extra);

    options.remove("musicalScale");
    options
}

pub(super) fn reference_extensions(extra: &Extra) -> Extra {
    let mut options = synthesis_extensions(extra);
    options.remove("timestampLMR");
    options.remove("timestampLRSR");

    if options.get("voicePresetName").is_some_and(Value::is_string) {
        options.insert("voicePresetName".into(), Value::String(String::new()));
    }

    if options.get("isInstrumental").and_then(Value::as_bool) != Some(true)
        && options
            .get("audio")
            .and_then(Value::as_object)
            .is_some_and(|audio| {
                audio.iter().all(|(key, value)| match key.as_str() {
                    "filename" => value.as_str() == Some(""),
                    "duration" | "bpm" => value.as_f64() == Some(0.0),
                    "alternativeBPMs" | "beatLocations" => {
                        value.as_array().is_some_and(Vec::is_empty)
                    }
                    _ => false,
                })
            })
    {
        options.remove("audio");
    }
    options
}

pub(super) fn project_extensions(extra: &Extra) -> Extra {
    let mut options = synthesis_extensions(extra);
    for key in ["loopBegin", "loopEnd", "loopEnabled"] {
        options.remove(key);
    }

    // Unknown mixer fields must still pass synthesis validation.
    if let Some(Value::Object(mixer)) = options.get_mut("projectMixer") {
        if mixer.get("linkRoomSettings").is_some_and(Value::is_boolean) {
            mixer.remove("linkRoomSettings");
        }
        if mixer.is_empty() {
            options.remove("projectMixer");
        }
    }
    options
}
