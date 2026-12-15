//! Fant, Liljencrants and Lin, A four-parameter model of glottal flow (1985).
//! Use a unit period and integrate both sections of the LF pulse analytically.
use super::{Result, ensure};
use rustfft::num_complex::Complex64 as C;
use std::f64::consts::{PI, TAU};

pub(super) struct Pulse {
    te: f64,
    ta: f64,
    omega: f64,
    decay: f64,
    growth: f64,
    gain: f64,
}
impl Pulse {
    pub(super) fn new(rd: f32) -> Result<Self> {
        ensure(rd > 0.0 && rd <= 10.0, "Invalid R1 glottal shape")?;
        let rd = f64::from(rd);
        let (ta, rk, rg) = if rd < 2.7 {
            let ta = if rd < 0.21 { 1e-6 } else { 0.048 * rd - 0.01 };
            let rk = 0.224 + 0.118 * rd;
            (ta, rk, 0.25 * rk / (0.11 * rd / (0.5 + 1.2 * rk) - ta))
        } else {
            let open = 1.0 - 1.0 / (2.17 * rd);
            let rg = 0.0093552 + 5.96 / (7.96 - 2.0 * open);
            (0.323 / rd, 2.0 * rg * open - 1.0428, rg)
        };
        let te = (1.0 + rk) / (2.0 * rg);
        let omega = 2.0 * PI * rg;
        let tail = 1.0 - te;
        ensure(tail > ta && te > 0.0, "Invalid LF return phase")?;
        let (mut lo, mut hi) = (0., 1. / ta);
        for _ in 0..48 {
            let e = (lo + hi) / 2.;
            if -(-tail * e).exp_m1() > ta * e {
                lo = e;
            } else {
                hi = e;
            }
        }
        let decay = (lo + hi) / 2.;
        let area = 1. / decay - tail * (-decay * tail).exp() / (decay * ta);
        let (sin, cos) = (omega * te).sin_cos();
        // Solve for zero net flow over the period.
        let mut growth = 0.0_f64;
        for _ in 0..16 {
            let exp = omega * (-growth * te).exp();
            let residual =
                sin * (area * (growth * growth + omega * omega) + growth) + exp - omega * cos;
            let derivative = sin * (2. * area * growth + 1.) - te * exp;
            if residual.abs() < 1e-12 {
                break;
            }
            growth -= residual / derivative;
        }
        let gain = -(-growth * te).exp() / sin;
        ensure(gain.is_finite(), "Invalid LF amplitude")?;
        Ok(Self {
            te,
            ta,
            omega,
            decay,
            growth,
            gain,
        })
    }

    pub(super) fn spectrum(&self, harmonic: f64) -> C {
        let w = TAU * harmonic;
        let q = C::new(self.growth, -w);
        let (s, c) = (self.omega * self.te).sin_cos();
        let opening = self.gain * ((q * self.te).exp() * (q * s - self.omega * c) + self.omega)
            / (q * q + self.omega * self.omega);
        let tail = 1. - self.te;
        let k = C::new(self.decay, w);
        let jw = C::new(0., w);
        let closing = ((1. - (-k * tail).exp()) / k
            - (-self.decay * tail).exp() * (1. - (-jw * tail).exp()) / jw)
            / (self.decay * self.ta);
        opening - (-jw * self.te).exp() * closing
    }
}
