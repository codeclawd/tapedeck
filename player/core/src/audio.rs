/// The only seam that differs between desktop (symphonia + cpal) and web (`<audio>`).
/// Every call returns at once; the work happens on the backend's own thread or in the browser.
pub trait AudioBackend {
    /// Start loading `stream_url` (already carrying `?t=<token>`) and play it when ready.
    fn load(&mut self, stream_url: &str);
    fn play(&mut self);
    fn pause(&mut self);
    fn seek(&mut self, seconds: f64);
    /// 0.0..=1.0
    fn set_volume(&mut self, volume: f32);
    fn position(&self) -> f64;
    fn duration(&self) -> Option<f64>;
    fn is_playing(&self) -> bool;
    /// True once the current track has played to its end.
    fn is_finished(&self) -> bool;
    /// Last load or decode error, if any.
    fn error(&self) -> Option<String>;
}
