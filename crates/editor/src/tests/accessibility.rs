use super::*;
use egui::accesskit::{
    Action, ActionData, ActionRequest, Role, TextPosition, TextSelection, TreeId,
};

fn request(action: Action, data: ActionData, target: Id) -> Event {
    Event::AccessKitActionRequest(ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node: target.accesskit_id(),
        data: Some(data),
    })
}

fn position(row: usize, column: usize) -> TextPosition {
    TextPosition {
        node: Id::unique(NAME).with(row).with(0_usize).accesskit_id(),
        character_index: column,
    }
}

fn select(anchor: TextPosition, focus: TextPosition) -> Event {
    let data = ActionData::SetTextSelection(TextSelection { anchor, focus });
    request(Action::SetTextSelection, data, Id::unique(NAME))
}

#[test]
fn screen_readers_get_the_text_and_the_selection() {
    let mut window = Window::new("é\r\n漢字");
    window.ctx.enable_accesskit();
    window.editor.options.name = "notes.txt".into();
    window.select(&[(0, 0), (4, 10)]);
    let (_, output) = window.output(vec![]);
    let tree = output.platform_output.accesskit_update.unwrap();
    let id = Id::unique(NAME).accesskit_id();
    let (_, node) = tree.nodes.iter().find(|(node, _)| *node == id).unwrap();
    assert_eq!(node.role(), Role::MultilineTextInput);
    assert_eq!(node.label(), Some("notes.txt"));
    assert_eq!(node.description(), Some("2 carets"));
    assert!(node.supports_action(Action::SetTextSelection));
    let selection = node.text_selection().unwrap();
    assert_eq!(selection.anchor, position(1, 0));
    assert_eq!(selection.focus, position(1, 2));
    let rows = tree.nodes.iter();
    let rows = rows.filter(|(_, node)| node.role() == Role::TextRun);
    let rows: Vec<_> = rows.filter_map(|(_, node)| node.value()).collect();
    assert!(rows.contains(&"é\n") && rows.contains(&"漢字"), "{rows:?}");
}

#[test]
fn they_can_select_and_replace_the_text() {
    let mut window = Window::new("é\r\n漢字");
    window.ctx.enable_accesskit();
    window.select(&[(0, 0), (4, 4)]);
    window.frame(vec![select(position(1, 0), position(1, 2))]);
    assert_eq!(window.selections(), [(4, 10)]);
    let value = ActionData::Value("new".into());
    window.frame(vec![request(Action::SetValue, value, Id::unique(NAME))]);
    assert_eq!(window.buffer.text(), "new");
    window.buffer.undo();
    assert_eq!(window.buffer.text(), "é\r\n漢字");
}

#[test]
fn requests_that_do_not_fit_change_nothing() {
    let mut window = Window::new("e\u{301}x");
    window.ctx.enable_accesskit();
    window.select(&[(3, 3)]);
    let value = ActionData::Value("no".into());
    window.frame(vec![
        request(Action::SetValue, value, Id::unique("elsewhere")),
        // Between a letter and its accent.
        select(position(0, 1), position(0, 1)),
    ]);
    assert_eq!(window.selections(), [(3, 3)]);
    assert_eq!(window.buffer.text(), "e\u{301}x");
}
