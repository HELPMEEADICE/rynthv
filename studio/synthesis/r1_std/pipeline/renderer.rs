//! Harmonic plus shaped-noise resynthesis from the transformed R1 frames.
mod glottal;
mod noise;
mod periodic;
mod waves;

use super::{
    Result, cancel,
    data::{Config, Frame},
    ensure,
};
use rustfft::FftPlanner;
use std::sync::atomic::AtomicBool;

pub(super) fn noise_axis(c: &Config) -> Vec<f32> {
    let span = (c.nyquist / c.warp).ln_1p();
    (0..c.bins)
        .map(|k| c.warp * (span * k as f32 / c.bins as f32).exp_m1())
        .collect()
}

#[derive(Clone, Copy)]
pub(super) struct SourcePhases;
impl SourcePhases {
    pub fn evaluate(&self, rd: f32, original: f32, target: f32, count: usize) -> Result<Vec<f32>> {
        ensure(
            count <= 1600 && original >= 20.0 && target >= 30.0,
            "Invalid R1 harmonic extension",
        )?;
        let pulse = glottal::Pulse::new(rd)?;
        (1..=count)
            .map(|i| {
                let angle = pulse
                    .spectrum(i as f64 * target as f64 / original as f64)
                    .arg();
                ensure(angle.is_finite(), "Invalid LF phase")?;
                Ok(angle as f32)
            })
            .collect()
    }
}

fn sample(values: &[f32], x: f32) -> f32 {
    let index = (x as usize).min(values.len() - 1);
    let a = values[index];
    let b = values.get(index + 1).copied().unwrap_or(a);
    a + (b - a) * x.fract()
}

pub(super) fn render(
    c: &Config,
    frames: &[Frame],
    spectra: &[Option<Vec<f32>>],
    flag: &AtomicBool,
    emit: &mut dyn FnMut(usize, &[f32]) -> Result<()>,
) -> Result<Vec<f32>> {
    ensure(
        (2..=8192).contains(&frames.len()) && frames.len() == spectra.len(),
        "Invalid R1 frame extent",
    )?;
    let rate = 2.0 * c.nyquist;
    let hop = c.hop * rate;
    let count = (((frames.len() + 1) as f32 * c.hop) * rate).round() as usize;
    ensure(
        (1..=4_194_304).contains(&count),
        "R1 output exceeds capacity",
    )?;
    let plan = waves::Waves::new(c, frames)?;
    let mut planner = FftPlanner::new();
    let mut generator = noise::Generator::new(c, &mut planner);
    let mut periodic = vec![0.; count];
    let mut noise = vec![0.; count];
    let mut output = Vec::with_capacity(count);
    let mut cycles = 0.0_f64;
    // Each frame contributes up to one hop on either side of its center.
    // Only publish samples that cannot be touched by the following frame.
    for (i, (frame, spectrum)) in frames.iter().zip(spectra).enumerate() {
        cancel(flag)?;
        let center = (i as f32 * hop).round() as usize;
        let begin = center.saturating_sub(hop.ceil() as usize);
        let end = (center + hop.ceil() as usize + 1).min(count);
        cycles = (cycles + f64::from(frame.f0) * f64::from(c.hop)).fract();
        let phase = (cycles * std::f64::consts::TAU) as f32;
        let offset = center - begin;
        let mut tone = vec![0.; end - begin];
        if frame.f0 > 0. {
            let spectrum = spectrum
                .as_deref()
                .ok_or_else(|| super::StdError::Invalid("Missing R1 spectrum".into()))?;
            periodic::add(&mut planner, c, frame, spectrum, phase, offset, &mut tone)?;
        }
        let hiss = generator.frame(c, frame, phase, offset, tone.len())?;
        for (j, y) in tone.into_iter().enumerate() {
            let window = 0.5
                + 0.5
                    * (std::f32::consts::PI * ((j as f32 - offset as f32) / hop).clamp(-1., 1.))
                        .cos();
            periodic[begin + j] += window * y;
            noise[begin + j] += window.sqrt() * hiss[j];
        }
        let start = output.len();
        let limit = if i + 1 == frames.len() {
            count
        } else {
            (((i + 1) as f32 * hop).round() as usize).saturating_sub(hop.ceil() as usize)
        };
        if limit >= start + 4096 || limit == count {
            let pcm = plan.mix(&periodic[start..limit], &noise[start..limit], start);
            ensure(pcm.iter().all(|x| x.is_finite()), "Nonfinite R1 audio")?;
            emit(start, &pcm)?;
            output.extend(pcm);
        }
    }
    Ok(output)
}
