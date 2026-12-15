#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::{android_event, run_android, wake_android};

#[cfg(all(target_arch = "wasm32", feature = "web"))]
mod web;
