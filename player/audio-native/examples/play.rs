//! cargo run -p tapedeck-audio-native --example play -- <video_id>
//! Env: TAPEDECK_URL (default http://127.0.0.1:4540), TAPEDECK_TOKEN.
//! Plays 6 s, seeks to 60 s, plays 4 s, pauses 1 s, resumes 2 s; prints timings.
use std::time::{Duration, Instant};
use tapedeck_audio_native::NativePlayer;
use tapedeck_core::{AudioBackend, Client};

fn main() {
    let vid = std::env::args().nth(1).expect("usage: play <video_id>");
    let base = std::env::var("TAPEDECK_URL").unwrap_or_else(|_| "http://127.0.0.1:4540".into());
    let client = Client::new(&base, std::env::var("TAPEDECK_TOKEN").ok()).unwrap();
    let mut p = NativePlayer::new().expect("audio output");
    println!("output rate {} Hz", p.output_rate());
    p.set_volume(std::env::var("VOLUME").ok().and_then(|v| v.parse().ok()).unwrap_or(0.15));

    let t0 = Instant::now();
    p.load(&client.stream_url(&vid));
    while p.position() <= 0.0 {
        if let Some(e) = p.error() {
            panic!("{e}");
        }
        assert!(t0.elapsed() < Duration::from_secs(15), "no audio after 15 s");
        std::thread::sleep(Duration::from_millis(5));
    }
    println!("first audio after {:?}", t0.elapsed());
    std::thread::sleep(Duration::from_secs(6));
    println!("pos {:.2} dur {:?}", p.position(), p.duration());

    let t1 = Instant::now();
    p.seek(60.0);
    while !(59.0..62.0).contains(&p.position()) {
        assert!(t1.elapsed() < Duration::from_secs(10), "seek never landed (pos {})", p.position());
        std::thread::sleep(Duration::from_millis(5));
    }
    println!("seek landed at {:.2} after {:?}", p.position(), t1.elapsed());
    std::thread::sleep(Duration::from_secs(4));

    p.pause();
    std::thread::sleep(Duration::from_millis(100));
    let held = p.position();
    std::thread::sleep(Duration::from_secs(1));
    assert!((p.position() - held).abs() < 0.05, "position moved while paused");
    p.play();
    std::thread::sleep(Duration::from_secs(2));
    println!("pos {:.2} (pause held still); error {:?}", p.position(), p.error());
}
