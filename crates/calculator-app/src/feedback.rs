#[cfg(not(target_arch = "wasm32"))]
pub fn click() {
    use std::sync::{Mutex, OnceLock};
    static OUTPUT: OnceLock<Mutex<Option<rodio::MixerDeviceSink>>> = OnceLock::new();
    let output =
        OUTPUT.get_or_init(|| Mutex::new(rodio::DeviceSinkBuilder::open_default_sink().ok()));
    if let Ok(output) = output.lock()
        && let Some(stream) = output.as_ref()
    {
        stream.mixer().add(click_tone());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn click_tone() -> impl rodio::Source {
    use rodio::Source;
    rodio::source::SineWave::new(900.0)
        .take_duration(std::time::Duration::from_millis(12))
        .amplify(0.08)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn click_is_short_and_audible_without_opening_an_audio_device() {
    use rodio::Source;
    let tone = click_tone();
    let rate = tone.sample_rate().get() as f32;
    let samples: Vec<_> = tone.take(rate as usize).collect();
    assert!((samples.len() as f32 - rate * 0.012).abs() <= 1.0);
    let peak = samples.into_iter().map(f32::abs).fold(0.0, f32::max);
    assert!((0.079..=0.081).contains(&peak));
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(module = "/src/audio.js")]
extern "C" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = configureSound)]
    pub fn configure_sound(enabled: bool);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = playClick)]
    fn play_click();
}
#[cfg(target_arch = "wasm32")]
pub fn click() {
    play_click();
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = "
export function hapticsSupported() {
    try { return typeof navigator.vibrate === 'function'; } catch (_) { return false; }
}
export function vibrateSafely() {
    try { if (typeof navigator.vibrate === 'function') navigator.vibrate(8); } catch (_) {}
}
")]
extern "C" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = hapticsSupported)]
    fn haptics_supported() -> bool;
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = vibrateSafely)]
    fn vibrate_safely();
}

pub fn supports_haptics() -> bool {
    #[cfg(target_arch = "wasm32")]
    return haptics_supported();
    #[cfg(not(target_arch = "wasm32"))]
    false
}

pub fn vibrate() {
    #[cfg(target_arch = "wasm32")]
    vibrate_safely();
}
