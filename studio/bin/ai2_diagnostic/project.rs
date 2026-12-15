//! The production editor owner path, without creating an application window.
use rynthv_studio::synthesis::{
    plan::Planner,
    score::{ExplicitScore, LyricFrontend, PreparedPhrase},
    voice::{PreparedVoice, VoiceInventory},
};
use std::path::Path;

pub(super) fn prepare(
    path: &Path,
    resources: &Path,
    inventory: &VoiceInventory,
    voice: &PreparedVoice,
    section: Option<usize>,
) -> Result<(ExplicitScore, PreparedPhrase), Box<dyn std::error::Error>> {
    let project = rynthv_studio::storage::load(path)?;
    let mut planner = Planner::default();
    let plan = planner.update(&project, 0, |_| Some(inventory.identity().to_owned()));
    if plan.requests.len() != 1 && section.is_none() {
        return Err(
            "Project contains multiple sounding sections; choose --section INDEX in planner order"
                .into(),
        );
    }
    let input = &plan
        .requests
        .values()
        .nth(section.unwrap_or(0))
        .ok_or("Project section index is outside the render plan")?
        .input;
    let config = inventory
        .configuration
        .as_ref()
        .ok_or("Voice metadata is unavailable")?;
    let lexicon = LyricFrontend::for_voice(resources, config)?;
    let tree = voice.model("duration")?;
    let score = ExplicitScore::from_owner(input, &lexicon, tree, voice.family)?;
    let phrase =
        rynthv_studio::synthesis::score::prepare_owner(input, &lexicon, tree, voice.family)?;
    Ok((score, phrase))
}

pub(super) fn save_audio(
    path: &Path,
    voice: &PreparedVoice,
    phrase: &PreparedPhrase,
    output: &rynthv_studio::synthesis::engine::AcousticRender,
) -> Result<f64, Box<dyn std::error::Error>> {
    let mut vocoder =
        rynthv_studio::synthesis::stages::vocoder::VocoderStage::prepare(voice.model("vocoder")?)?;
    let origin = phrase.start_seconds
        + output.timbre.first_frame as f64 * rynthv_studio::synthesis::score::FRAME_SECONDS;
    if voice.family == rynthv_studio::synthesis::voice::VoiceFamily::Sv2 {
        vocoder.set_editor_controls(&output.prepared.phrase, origin);
        let seeds = rynthv_studio::synthesis::stages::vocoder::noise_seeds::for_phrase(
            &output.prepared.phrase,
            output.timbre.first_frame,
        )?;
        vocoder.set_editor_seed_source(seeds.into());
    }
    if voice.family == rynthv_studio::synthesis::voice::VoiceFamily::Sv2Compatible {
        vocoder.set_compatible_dispatch();
    }
    let pcm =
        vocoder.render_components(&output.timbre.acoustics, output.timbre.controls.as_ref())?;
    let pcm = rynthv_studio::synthesis::engine::PcmComponents::new(origin, pcm)?;
    let audio = pcm.publish(phrase.visible_begin_seconds, phrase.visible_end_seconds)?;
    rynthv_studio::synthesis::audio::save_wav(path, &audio)?;
    Ok(audio.start_seconds())
}
