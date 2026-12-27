//! What the last actions reported, where each message goes, and how long it stays.
//!
//! One rule decides where a message goes. Routine results fade from the status
//! line. Warnings, and results you may want to act on, pop up as a toast for a
//! while. Errors stay in a toast until they are dismissed. Losing work is a
//! dialog, which is not handled here.
//!
//! No clock here: callers pass the current time, so the rules can be tested.
use super::Command;

/// Seconds a message stays in the status line, and then takes to fade out.
const STATUS_SECS: f64 = 5.0;
const FADE_SECS: f64 = 0.4;
/// Seconds a toast stays, unless it is an error.
const TOAST_SECS: f64 = 10.0;
/// Least time a toast stays after the pointer or keyboard focus leaves it.
const LINGER_SECS: f64 = 4.0;
/// Most toasts shown at once; older ones stay in the notifications list.
const MAX_TOASTS: usize = 3;
const MAX_HISTORY: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Severity {
    Info,
    Success,
    Warning,
    Error,
}

/// A result, before it is given a time and an identity.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Draft {
    severity: Severity,
    text: String,
    detail: String,
    action: Option<(&'static str, Command)>,
    key: Option<&'static str>,
}

impl Draft {
    pub(crate) fn new(severity: Severity, text: impl Into<String>) -> Self {
        Self {
            severity,
            text: text.into(),
            detail: String::new(),
            action: None,
            key: None,
        }
    }

    pub(crate) fn detail(self, detail: impl Into<String>) -> Self {
        Self {
            detail: detail.into(),
            ..self
        }
    }

    /// Offer something to do about it, which also makes it a toast.
    pub(crate) fn action(self, label: &'static str, command: Command) -> Self {
        Self {
            action: Some((label, command)),
            ..self
        }
    }

    /// A newer notice with the same key replaces this one.
    pub(crate) fn key(self, key: &'static str) -> Self {
        Self {
            key: Some(key),
            ..self
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Notice {
    pub(crate) id: u64,
    pub(crate) severity: Severity,
    pub(crate) text: String,
    pub(crate) detail: String,
    pub(crate) action: Option<(&'static str, Command)>,
    key: Option<&'static str>,
    /// In seconds since the app started.
    pub(crate) time: f64,
    /// How many times the same message arrived in a row.
    pub(crate) count: u32,
    /// It pops up, and is kept in the notifications list.
    toast: bool,
    /// When its toast leaves by itself; None while it waits to be dismissed.
    until: Option<f64>,
    dismissed: bool,
    read: bool,
}

#[derive(Default)]
pub(crate) struct Notices {
    history: Vec<Notice>,
    next_id: u64,
}

impl Notices {
    pub(crate) fn post(&mut self, draft: Draft, now: f64) {
        let until = (draft.severity != Severity::Error).then_some(now + TOAST_SECS);
        if let Some(last) = self.history.last_mut()
            && !last.dismissed
            && (last.severity, &last.text, &last.detail, &last.action)
                == (draft.severity, &draft.text, &draft.detail, &draft.action)
        {
            last.count += 1;
            last.time = now;
            last.until = until;
            last.read = false;
            return;
        }
        if let Some(key) = draft.key {
            self.retract(key);
        }
        self.next_id += 1;
        let urgent = matches!(draft.severity, Severity::Warning | Severity::Error);
        self.history.push(Notice {
            id: self.next_id,
            severity: draft.severity,
            text: draft.text,
            detail: draft.detail,
            toast: urgent || draft.action.is_some(),
            action: draft.action,
            key: draft.key,
            time: now,
            count: 1,
            until,
            dismissed: false,
            read: false,
        });
        if self.history.len() > MAX_HISTORY {
            // Status text goes first, so it cannot push out what the list keeps.
            let oldest = self.history.iter().position(|notice| !notice.toast);
            self.history.remove(oldest.unwrap_or(0));
        }
    }

    /// What it offered is no longer possible.
    pub(crate) fn retract(&mut self, key: &str) {
        for notice in &mut self.history {
            if notice.key == Some(key) {
                notice.dismissed = true;
                notice.action = None;
            }
        }
    }

    /// The newest notice, if it is still worth showing in the status line, with
    /// its opacity. One that pops up is left to its toast.
    pub(crate) fn status(&self, now: f64) -> Option<(&Notice, f32)> {
        let notice = self.history.last().filter(|notice| !notice.toast)?;
        let faded = (now - notice.time - STATUS_SECS) / FADE_SECS;
        (faded < 1.0).then(|| (notice, (1.0 - faded).clamp(0.0, 1.0) as f32))
    }

    /// Toasts to draw, newest first.
    pub(crate) fn toasts(&self, now: f64) -> Vec<Notice> {
        let newest = self.history.iter().rev().filter(|notice| {
            notice.toast && !notice.dismissed && notice.until.is_none_or(|until| now < until)
        });
        newest.take(MAX_TOASTS).cloned().collect()
    }

    /// Seconds until something changes by itself, to draw it in time.
    pub(crate) fn next_change(&self, now: f64) -> Option<f64> {
        let toasts = self.toasts(now);
        let ends = toasts.iter().filter_map(|notice| notice.until);
        let status = self.status(now).map(|(notice, opacity)| {
            if opacity < 1.0 {
                now
            } else {
                notice.time + STATUS_SECS
            }
        });
        let next = ends.chain(status).reduce(f64::min)?;
        Some((next - now).max(0.0))
    }

    /// Keep a toast from leaving while it is pointed at or has focus.
    pub(crate) fn hold(&mut self, id: u64, now: f64) {
        if let Some(until) = self.find(id).and_then(|notice| notice.until.as_mut()) {
            *until = until.max(now + LINGER_SECS);
        }
    }

    pub(crate) fn dismiss(&mut self, id: u64) {
        if let Some(notice) = self.find(id) {
            notice.dismissed = true;
            notice.read = true;
        }
    }

    /// Its action was chosen; it is not offered twice.
    pub(crate) fn act(&mut self, id: u64) -> Option<Command> {
        self.dismiss(id);
        let (_, command) = self.find(id)?.action.take()?;
        Some(command)
    }

    fn find(&mut self, id: u64) -> Option<&mut Notice> {
        self.history.iter_mut().find(|notice| notice.id == id)
    }

    /// Everything that was reported, oldest first.
    pub(crate) fn history(&self) -> &[Notice] {
        &self.history
    }

    /// Everything that popped up, newest first.
    pub(crate) fn list(&self) -> impl Iterator<Item = &Notice> {
        self.history.iter().rev().filter(|notice| notice.toast)
    }

    pub(crate) fn unread(&self) -> usize {
        self.list().filter(|notice| !notice.read).count()
    }

    pub(crate) fn mark_read(&mut self) {
        for notice in &mut self.history {
            notice.read = true;
        }
    }

    pub(crate) fn clear(&mut self) {
        self.history.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(severity: Severity) -> Draft {
        Draft::new(severity, format!("{severity:?}"))
    }

    fn texts(notices: &Notices, now: f64) -> Vec<String> {
        let toasts = notices.toasts(now).into_iter();
        toasts.map(|notice| notice.text).collect()
    }

    #[test]
    fn routine_results_fade_from_the_status_line() {
        let mut notices = Notices::default();
        notices.post(draft(Severity::Success), 1.0);
        assert!(texts(&notices, 1.0).is_empty());
        assert_eq!(notices.unread(), 0);
        assert_eq!(notices.status(2.0).unwrap().1, 1.0);
        assert_eq!(notices.next_change(2.0), Some(4.0));
        let (_, opacity) = notices.status(6.2).unwrap();
        assert!(opacity > 0.4 && opacity < 0.6, "{opacity}");
        assert!(notices.status(6.5).is_none());
        assert_eq!(notices.next_change(6.5), None);
    }

    #[test]
    fn warnings_leave_and_errors_wait_to_be_dismissed() {
        let mut notices = Notices::default();
        notices.post(draft(Severity::Error), 0.0);
        notices.post(draft(Severity::Warning), 0.0);
        assert_eq!(texts(&notices, 9.0), ["Warning", "Error"]);
        assert_eq!(texts(&notices, 10.0), ["Error"]);
        notices.dismiss(1);
        assert!(texts(&notices, 10.0).is_empty());
        assert_eq!(notices.list().count(), 2);
    }

    #[test]
    fn a_toast_does_not_leave_from_under_the_pointer() {
        let mut notices = Notices::default();
        notices.post(draft(Severity::Warning), 0.0);
        notices.hold(1, 9.5);
        assert_eq!(notices.toasts(13.0).len(), 1);
        assert!(notices.toasts(13.5).is_empty());
    }

    #[test]
    fn an_action_is_offered_once_and_only_by_the_newest() {
        let mut notices = Notices::default();
        let offer = |text: &str| {
            Draft::new(Severity::Info, text)
                .action("Undo", Command::UndoDelete)
                .key("deleted")
        };
        notices.post(offer("first"), 0.0);
        notices.post(offer("second"), 1.0);
        assert_eq!(texts(&notices, 1.0), ["second"]);
        assert_eq!(notices.act(1), None);
        assert_eq!(notices.act(2), Some(Command::UndoDelete));
        assert_eq!(notices.act(2), None);
    }

    #[test]
    fn repeated_messages_are_counted() {
        let mut notices = Notices::default();
        for time in 0..3 {
            notices.post(draft(Severity::Error), f64::from(time));
        }
        assert_eq!(notices.toasts(3.0)[0].count, 3);
        notices.mark_read();
        assert_eq!(notices.unread(), 0);
    }

    #[test]
    fn the_history_is_limited_and_keeps_toasts_longest() {
        let mut notices = Notices::default();
        notices.post(draft(Severity::Error), 0.0);
        for index in 0..2 * MAX_HISTORY {
            notices.post(Draft::new(Severity::Info, index.to_string()), 1.0);
        }
        assert_eq!(notices.history().len(), MAX_HISTORY);
        assert_eq!(notices.list().count(), 1);
    }
}
