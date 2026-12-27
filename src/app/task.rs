//! Work on a thread of its own, so the window never freezes. It reports how far
//! it is, can be stopped, and wakes the window when there is news.
use eframe::egui::Context;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, Sender, TryRecvError, channel},
    },
    thread,
};

enum News {
    Progress(f32),
    Ended(Result<String, String>),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Done(String),
    Failed(String),
    Cancelled,
}

/// The side of the work: what it uses to report.
pub(crate) struct Reporter {
    news: Sender<News>,
    stop: Arc<AtomicBool>,
    ctx: Context,
}

impl Reporter {
    /// Tell how much is done, from 0 to 1. Returns whether to go on; work that
    /// is told to stop should return soon, with any result.
    pub(crate) fn progress(&self, share: f32) -> bool {
        self.send(News::Progress(share));
        !self.stop.load(Ordering::Relaxed)
    }

    fn send(&self, news: News) {
        // Nobody listens any more once the app has moved on.
        let _ = self.news.send(news);
        self.ctx.request_repaint();
    }
}

/// The side of the window.
pub(crate) struct Task {
    pub(crate) name: String,
    pub(crate) progress: f32,
    news: Receiver<News>,
    stop: Arc<AtomicBool>,
}

impl Task {
    pub(crate) fn start(
        name: impl Into<String>,
        ctx: &Context,
        work: impl FnOnce(&Reporter) -> Result<String, String> + Send + 'static,
    ) -> Self {
        let (sender, news) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let reporter = Reporter {
            news: sender,
            stop: stop.clone(),
            ctx: ctx.clone(),
        };
        thread::spawn(move || {
            // Moved in, so that it is dropped even if the work panics.
            let reporter = reporter;
            let result = work(&reporter);
            reporter.send(News::Ended(result));
        });
        Self {
            name: name.into(),
            progress: 0.0,
            news,
            stop,
        }
    }

    pub(crate) fn cancel(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    pub(crate) fn cancelling(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// Take in the news; to be called every frame until it returns an outcome.
    pub(crate) fn poll(&mut self) -> Option<Outcome> {
        loop {
            return match self.news.try_recv() {
                Ok(News::Progress(share)) => {
                    self.progress = share.clamp(0.0, 1.0);
                    continue;
                }
                Ok(News::Ended(_)) if self.cancelling() => Some(Outcome::Cancelled),
                Ok(News::Ended(Ok(text))) => Some(Outcome::Done(text)),
                Ok(News::Ended(Err(text))) => Some(Outcome::Failed(text)),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => {
                    Some(Outcome::Failed("It stopped unexpectedly.".into()))
                }
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn wait(mut task: Task) -> (Outcome, f32) {
        let started = Instant::now();
        loop {
            if let Some(outcome) = task.poll() {
                return (outcome, task.progress);
            }
            assert!(started.elapsed() < Duration::from_secs(10), "no outcome");
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn work_reports_its_progress_and_result() {
        let ctx = Context::default();
        let task = Task::start("Work", &ctx, |report| {
            report.progress(0.5);
            Ok("fine".into())
        });
        assert_eq!(wait(task), (Outcome::Done("fine".into()), 0.5));
        let task = Task::start("Work", &ctx, |_| Err("offline".into()));
        assert_eq!(wait(task).0, Outcome::Failed("offline".into()));
    }

    #[test]
    fn work_stops_when_asked() {
        let task = Task::start("Endless", &Context::default(), |report| {
            while report.progress(0.1) {
                thread::sleep(Duration::from_millis(1));
            }
            Ok("ignored".into())
        });
        task.cancel();
        assert_eq!(wait(task).0, Outcome::Cancelled);
    }

    #[test]
    fn a_panic_is_a_failure_and_not_a_wait_without_end() {
        let task = Task::start("Broken", &Context::default(), |_| {
            // Without a report of the panic on the console.
            std::panic::resume_unwind(Box::new(()))
        });
        assert!(matches!(wait(task).0, Outcome::Failed(_)));
    }
}
