use std::io::{self, IsTerminal, Write};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread;
use std::time::Duration;

const FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠣", "⠏"];
const FRAME_MS: u64 = 80;

pub struct Spinner {
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
    active: bool,
}

impl Spinner {
    /// スピナーを生成する。stderr が TTY でない場合は表示しない。
    pub fn new(message: impl Into<String>) -> Self {
        let message = message.into();
        if !io::stderr().is_terminal() {
            return Self::noop();
        }
        let stop = Arc::new(AtomicBool::new(false));
        let stop_clone = stop.clone();
        let handle = thread::spawn(move || {
            let mut i = 0usize;
            while !stop_clone.load(Ordering::Relaxed) {
                eprint!("\r{} {}", FRAMES[i % FRAMES.len()], message);
                let _ = io::stderr().flush();
                i += 1;
                thread::sleep(Duration::from_millis(FRAME_MS));
            }
            eprint!("\r\x1b[2K");
            let _ = io::stderr().flush();
        });
        Self { stop, thread: Some(handle), active: true }
    }

    /// show が false の場合はスピナーを表示しない（デバッグモード用）。
    pub fn new_if(message: impl Into<String>, show: bool) -> Self {
        if show { Self::new(message) } else { Self::noop() }
    }

    fn noop() -> Self {
        Self { stop: Arc::new(AtomicBool::new(true)), thread: None, active: false }
    }

    /// スピナーを停止し完了メッセージを表示する。
    pub fn done(mut self, message: &str) {
        self.stop_inner();
        if self.active && !message.is_empty() {
            eprintln!("{}", message);
        }
    }

    fn stop_inner(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for Spinner {
    fn drop(&mut self) {
        self.stop_inner();
    }
}
