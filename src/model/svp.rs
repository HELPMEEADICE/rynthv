//! Shared SVP file contract for Studio and the headless / mobile editor.
pub const SVP_VERSION: i32 = 204;
pub const SVP_MIN_VERSION: i32 = 113;
pub const SV1_VERSION_MAX: i32 = 179;

pub fn svp_json(bytes: &[u8]) -> &[u8] {
    let json = bytes
        .strip_prefix(&[0xef, 0xbb, 0xbf])
        .unwrap_or(bytes)
        .trim_ascii_end();
    json.strip_suffix(&[0]).unwrap_or(json).trim_ascii_end()
}
