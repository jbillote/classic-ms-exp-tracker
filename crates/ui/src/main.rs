use std::time::Instant;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::*;

struct TimerView {
    timer: Entity<Timer>,
}

struct Timer {
    start: Instant,
    paused: bool,
    stopped: bool,
}

impl TimerView {
    fn new(cx: &mut Context<Self>) -> Self {
        let timer = cx.new(|_| Timer {
            start: Instant::now(),
            paused: false,
            stopped: true,
        });

        Self {
            timer,
        }
    }
}

impl Render for TimerView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let stopped = self.timer.read(cx).stopped;

        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child("Hello World!")
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("start-stop")
                            .primary()
                            .label(if stopped { "Start" } else { "Stop" })
                            .on_click(cx.listener(|this, _, _, cx| {
                                let stopped = this.timer.read(cx).stopped;
                                if stopped {
                                    this.timer.update(cx, |timer, cx| {
                                        timer.stopped = false;
                                        timer.paused = false;
                                        timer.start = Instant::now();
                                        cx.notify();
                                    });
                                } else {
                                    this.timer.update(cx, |timer, cx| {
                                        timer.stopped = true;
                                        timer.paused = false;
                                        cx.notify();
                                    })
                                }
                            })),
                    )
                    .child(
                        Button::new("pause")
                            .primary()
                            .label("Pause")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let elapsed = this.timer.read(cx).start.elapsed().as_secs();
                                println!("{:02}:{:02}:{:02}", elapsed / 3600, (elapsed / 60) % 60, elapsed % 60);
                            })),
                    ),
            )
    }
}

fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx| { 
            init(cx);

            let bounds = Bounds::centered(None, size(px(1024.), px(768.)), cx);

            open_window(WindowOptions{
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            }, cx, |window,cx| {
                window.set_window_title("Katsuragi");
                cx.new(TimerView::new)
            })
            .expect("Failed to open window");
        })
}