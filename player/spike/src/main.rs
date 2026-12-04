//! Spike: can iced give a Raycast-style frosted window on macOS, and scroll a
//! 10,000-row list smoothly? Auto-scrolls for 5 s, then prints frame timings and exits.
//! Run: cargo run --release -p tapedeck-spike
use iced::widget::{column, container, operation, row, scrollable, space, text};
use iced::{Color, Element, Font, Length, Subscription, Task, window};
use std::time::Instant;

const ROWS: usize = 10_000;
const ROW_H: f32 = 44.0;
const SCROLL_PX_PER_S: f32 = 1_400.0;
const BENCH_SECS: f32 = 5.0;

fn list_id() -> iced::widget::Id {
    iced::widget::Id::new("list")
}

struct Spike {
    offset: f32,
    viewport_h: f32,
    started: Option<Instant>,
    frames: Vec<Instant>,
    vibrancy: Option<Result<(), String>>,
}

#[derive(Debug, Clone)]
enum Message {
    Vibrancy(Result<(), String>),
    Scrolled(scrollable::Viewport),
    Frame(Instant),
}

fn boot() -> (Spike, Task<Message>) {
    let apply = window::latest().and_then(|id| {
        window::run(id, |w| {
            #[cfg(target_os = "macos")]
            {
                use window_vibrancy::{NSVisualEffectMaterial, NSVisualEffectState, apply_vibrancy};
                apply_vibrancy(w, NSVisualEffectMaterial::HudWindow, Some(NSVisualEffectState::Active), Some(14.0))
                    .map_err(|e| e.to_string())
            }
            #[cfg(not(target_os = "macos"))]
            {
                let _ = w;
                Err("vibrancy is macOS-only".to_string())
            }
        })
    });
    (
        Spike { offset: 0.0, viewport_h: 800.0, started: None, frames: Vec::with_capacity(2000), vibrancy: None },
        apply.map(Message::Vibrancy),
    )
}

fn update(s: &mut Spike, m: Message) -> Task<Message> {
    match m {
        Message::Vibrancy(r) => {
            println!("vibrancy: {r:?}");
            s.vibrancy = Some(r);
            Task::none()
        }
        Message::Scrolled(v) => {
            s.offset = v.absolute_offset().y;
            s.viewport_h = v.bounds().height;
            Task::none()
        }
        Message::Frame(now) => {
            let t0 = *s.started.get_or_insert(now);
            let el = (now - t0).as_secs_f32();
            s.frames.push(now);
            if el >= BENCH_SECS {
                report(&s.frames);
                return iced::exit();
            }
            operation::scroll_to(list_id(), scrollable::AbsoluteOffset { x: None, y: Some(el * SCROLL_PX_PER_S) })
        }
    }
}

fn report(frames: &[Instant]) {
    // Skip the first 30 frames (startup, shader compile).
    let mut d: Vec<f64> = frames.windows(2).skip(30).map(|w| (w[1] - w[0]).as_secs_f64() * 1000.0).collect();
    if d.is_empty() {
        println!("no frames measured");
        return;
    }
    let avg = d.iter().sum::<f64>() / d.len() as f64;
    d.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p = |q: f64| d[((d.len() - 1) as f64 * q) as usize];
    let over = d.iter().filter(|&&x| x > 2.0 * p(0.5)).count();
    println!(
        "frames {} | avg {:.2} ms ({:.0} fps) | p50 {:.2} | p99 {:.2} | max {:.2} ms | frames over 2x median: {}",
        d.len(),
        avg,
        1000.0 / avg,
        p(0.5),
        p(0.99),
        d[d.len() - 1],
        over
    );
}

fn view(s: &Spike) -> Element<'_, Message> {
    // Virtualised: only rows in (and just around) the viewport are built each frame.
    let first = ((s.offset / ROW_H).floor() as usize).saturating_sub(4).min(ROWS);
    let count = ((s.viewport_h / ROW_H).ceil() as usize + 8).min(ROWS - first);
    let dim = Color::from_rgba(1.0, 1.0, 1.0, 0.55);
    let rows = (first..first + count).map(|i| {
        container(
            row![
                text(format!("{:>5}", i + 1)).size(12).color(dim).font(Font::MONOSPACE).width(48),
                column![text(format!("Track title number {i}")).size(14), text("Artist name").size(12).color(dim)]
                    .spacing(2)
                    .width(Length::Fill),
                text("3:42").size(12).color(dim).font(Font::MONOSPACE),
            ]
            .spacing(12)
            .align_y(iced::Center),
        )
        .height(ROW_H)
        .padding([0, 16])
        .align_y(iced::Center)
        .into()
    });
    let list = column![space().height(first as f32 * ROW_H)]
        .extend(rows)
        .push(space().height((ROWS - first - count) as f32 * ROW_H));
    let title = match &s.vibrancy {
        Some(Ok(())) => "frosted window: on",
        Some(Err(_)) => "frosted window: failed",
        None => "frosted window: …",
    };
    column![
        container(text(title).size(13)).padding(16),
        scrollable(list).id(list_id()).on_scroll(Message::Scrolled).height(Length::Fill),
    ]
    .into()
}

fn subscription(_: &Spike) -> Subscription<Message> {
    window::frames().map(Message::Frame)
}

fn main() -> iced::Result {
    iced::application(boot, update, view)
        .title("tapedeck spike")
        .window_size((900.0, 700.0))
        .transparent(true)
        .style(|_, _| iced::theme::Style {
            background_color: Color::from_rgba(0.07, 0.07, 0.08, 0.35),
            text_color: Color::WHITE,
        })
        .subscription(subscription)
        .run()
}
