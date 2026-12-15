use super::{Config, FftPlanner, Frame, Result, ensure, sample};
use rustfft::{Fft, num_complex::Complex32 as C};
use std::{f32::consts::TAU, sync::Arc};

pub(super) struct Generator {
    inverse: Arc<dyn Fft<f32>>,
    bins: Vec<C>,
    positions: Vec<f32>,
    seed: u64,
}

impl Generator {
    pub(super) fn new(c: &Config, planner: &mut FftPlanner<f32>) -> Self {
        let n = ((c.hop * c.nyquist * 4.).ceil() as usize + 4).next_power_of_two();
        let log_span = (c.nyquist / c.warp).ln_1p();
        let positions = (0..=n / 2)
            .map(|k| {
                (2. * c.nyquist * k as f32 / n as f32 / c.warp).ln_1p() / log_span * c.bins as f32
            })
            .collect();
        Self {
            inverse: planner.plan_fft_inverse(n),
            bins: vec![C::default(); n],
            positions,
            seed: 0x62d5a387,
        }
    }

    pub(super) fn frame(
        &mut self,
        c: &Config,
        f: &Frame,
        phase: f32,
        offset: usize,
        len: usize,
    ) -> Result<Vec<f32>> {
        let psd = &f.noise.psd;
        ensure(
            psd.len() == c.bins
                && psd.iter().all(|v| v.abs() <= 200.)
                && f.noise.bands.len() == c.edges.len() + 1,
            "Invalid R1 noise geometry",
        )?;
        let n = self.bins.len();
        let rate = 2. * c.nyquist;
        let mut out = vec![0.; len];
        let mut start = 1;
        for (b, band) in f.noise.bands.iter().enumerate() {
            let edge = c.edges.get(b).copied().unwrap_or(c.nyquist);
            let end = ((edge / rate * n as f32).ceil() as usize).min(n / 2);
            self.bins.fill(C::default());
            for k in start..end {
                self.seed ^= self.seed << 13;
                self.seed ^= self.seed >> 7;
                self.seed ^= self.seed << 17;
                let angle = TAU * (self.seed >> 40) as f32 / 16777216.;
                let gain = 10.0_f32.powf(sample(psd, self.positions[k]) / 20.)
                    * (rate / (44100. * n as f32)).sqrt();
                self.bins[k] = C::from_polar(gain, angle);
                self.bins[n - k] = self.bins[k].conj();
            }
            start = end;
            self.inverse.process(&mut self.bins);
            let mut envelope = vec![band.dc; len];
            for (index, (&amp, &p)) in band.amplitudes.iter().zip(&band.phases).enumerate() {
                if amp == 0. || f.f0 == 0. {
                    continue;
                }
                let h = (index + 1) as f32;
                let step = TAU * h * f.f0 / rate;
                let mut v = C::from_polar(amp, p + phase * h - step * offset as f32);
                let rot = C::from_polar(1., step);
                for value in &mut envelope {
                    *value += v.re;
                    v *= rot;
                }
            }
            let mean = envelope.iter().map(|v| v.max(0.)).sum::<f32>() / len as f32;
            if mean > 0. {
                for (i, y) in out.iter_mut().enumerate() {
                    *y += self.bins[i].re * (envelope[i].max(0.) / mean).sqrt();
                }
            }
        }
        Ok(out)
    }
}
