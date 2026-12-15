mod archive;
mod archive_cache;
mod archive_file;
mod articulation;
mod attention;
mod auxiliary;
mod catalog;
mod completion;
mod conditional;
mod convolution;
mod ensemble;
mod features;
mod fourier;
mod kernels;
mod manifest;
mod metadata;
mod microphone;
mod naturalness;
mod oscillators;
mod padding;
mod polyphony;
mod program;
mod program_lifetime;
mod protocol;
mod random;
mod render;
mod resonance;
pub(super) mod rewrite;
mod room_response;
pub(super) mod room_stream;
pub(super) mod score;
mod stable;
mod stage_cache;
mod tensor;
mod vocabulary;
mod wave_replacement;
mod wave_stream;

pub(super) use catalog::scan;
pub(super) use ensemble::{EnsembleStream, prepare, prepare_with_pitch};
pub(super) use microphone::Microphones;
pub(super) use wave_replacement::open_waveform;
type Result<T> = std::result::Result<T, String>;
fn fail<T>(message: &str) -> Result<T> {
    Err(message.into())
}
fn hex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
        .collect()
}
fn id(s: &str) -> [u8; 16] {
    hex(s).try_into().unwrap()
}
fn u16at(b: &[u8], a: usize) -> u16 {
    u16::from_le_bytes(b[a..a + 2].try_into().unwrap())
}
fn u32at(b: &[u8], a: usize) -> u32 {
    u32::from_le_bytes(b[a..a + 4].try_into().unwrap())
}
fn u64at(b: &[u8], a: usize) -> u64 {
    u64::from_le_bytes(b[a..a + 8].try_into().unwrap())
}
