//! The `check` command: the example of a mode without a window. It prints
//! results to standard output and problems to standard error.
use crate::cli::{CheckArgs, Format};
use serde::Serialize;
use starter_core::{Checklist, Item, Progress};
use std::process::ExitCode;

#[derive(Serialize)]
struct Report<'a> {
    title: &'a str,
    #[serde(flatten)]
    progress: Progress,
    items: Vec<&'a Item>,
}

pub(crate) fn run(args: &CheckArgs) -> ExitCode {
    let list = match starter_core::load(&args.file) {
        Ok(list) => list,
        Err(error) => {
            eprintln!("{}: {error}", env!("CARGO_PKG_NAME"));
            return ExitCode::from(2);
        }
    };
    print!("{}", report(&list, args.format, args.open_only));
    if args.fail_if_open && list.progress().open() > 0 {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn report(list: &Checklist, format: Format, open_only: bool) -> String {
    let items = list.items.iter().filter(|item| !(open_only && item.done));
    let progress = list.progress();
    match format {
        Format::Json => {
            let report = Report {
                title: &list.title,
                progress,
                items: items.collect(),
            };
            serde_json::to_string_pretty(&report).expect("a report is valid JSON") + "\n"
        }
        Format::Text => {
            let lines = items.map(|item| {
                let mark = if item.done { 'x' } else { ' ' };
                format!("[{mark}] {}\n", item.title)
            });
            let Progress { done, total } = progress;
            let lines: String = lines.collect();
            format!("{lines}{}: {done} of {total} done\n", list.title)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_lists_the_items_and_ends_with_a_summary() {
        let mut list = Checklist::new("Trip");
        let id = list.add("Pack");
        list.add("Leave");
        list.item_mut(id).unwrap().done = true;
        assert_eq!(
            report(&list, Format::Text, false),
            "[x] Pack\n[ ] Leave\nTrip: 1 of 2 done\n"
        );
        assert_eq!(
            report(&list, Format::Text, true),
            "[ ] Leave\nTrip: 1 of 2 done\n"
        );
    }

    #[test]
    fn json_can_be_read_by_other_programs() {
        let text = report(&Checklist::sample(), Format::Json, true);
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!((&value["done"], &value["total"]), (&2.into(), &5.into()));
        assert_eq!(value["items"].as_array().unwrap().len(), 3);
    }
}
