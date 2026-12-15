use super::{Config, FftPlanner, Frame, Result, ensure, glottal::Pulse, sample};
use rustfft::num_complex::Complex32 as C;
use std::f32::consts::{PI, TAU};

// Recover the causal minimum-phase response from a real, even log spectrum.
fn minimum_phase(planner: &mut FftPlanner<f32>, db: &[f32]) -> Vec<f32> {
    let n = (4 * db.len()).next_power_of_two().max(64);
    let step = 2. * (db.len() + 1) as f32 / n as f32;
    let mut bins: Vec<_> = (0..n)
        .map(|k| {
            let x = (k.min(n - k) as f32 * step - 1.).max(0.);
            C::new(sample(db, x) * std::f32::consts::LN_10 / 20., 0.)
        })
        .collect();
    planner.plan_fft_inverse(n).process(&mut bins);
    for v in &mut bins[1..n / 2] {
        *v *= 2.;
    }
    bins[n / 2 + 1..].fill(C::default());
    planner.plan_fft_forward(n).process(&mut bins);
    let angles: Vec<_> = bins.iter().map(|v| v.im / n as f32).collect();
    (1..=db.len())
        .map(|h| sample(&angles, h as f32 / step))
        .collect()
}

pub(super) fn add(
    planner: &mut FftPlanner<f32>,
    c: &Config,
    frame: &Frame,
    spectrum: &[f32],
    phase: f32,
    offset: usize,
    dst: &mut [f32],
) -> Result<()> {
    ensure(
        spectrum.len() == 1025
            && spectrum.iter().all(|v| v.abs() <= 200.)
            && !frame.phases.is_empty(),
        "Invalid R1 vocal tract spectrum",
    )?;
    let db: Vec<_> = (1..=frame.phases.len())
        .map(|h| sample(spectrum, 1024. * frame.f0 * h as f32 / c.nyquist))
        .collect();
    let angles = minimum_phase(planner, &db);
    let pulse = Pulse::new(frame.rd)?;
    let first = pulse.spectrum(1.).norm() as f32;
    ensure(first > 0. && first.is_finite(), "Invalid R1 fundamental")?;
    let resistance = 128. / (9. * PI * PI);
    let inductance = 8. * c.lip / (300. * PI * 340.);
    for (i, &source) in frame.phases.iter().enumerate() {
        let h = (i + 1) as f32;
        let w = TAU * frame.f0 * h;
        let lip = C::new(0., w * inductance * resistance) / C::new(resistance, w * inductance);
        let gain =
            10.0_f32.powf(db[i] / 20.) * (pulse.spectrum(h as f64).norm() as f32) / (h * first);
        let step = w / (2. * c.nyquist);
        let rotation = C::from_polar(1., step);
        let mut value =
            lip * C::from_polar(gain, angles[i] + source + phase * h - offset as f32 * step);
        for y in dst.iter_mut() {
            *y += value.re;
            value *= rotation;
        }
    }
    Ok(())
}
