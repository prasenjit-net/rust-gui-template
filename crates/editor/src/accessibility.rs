//! What screen readers know about the editor, and what they can do in it.
use crate::{
    Geometry,
    text::{Buffer, Selection},
};
use egui::{
    Event, Response, Ui, WidgetInfo,
    accesskit::{Action, ActionData, ActionRequest, Role},
    os::OperatingSystem,
    text_selection::{CCursorRange, accesskit_text},
};

/// They see one selection, the primary one.
fn cursors(geometry: &Geometry, buffer: &Buffer) -> CCursorRange {
    let primary = buffer.selections().primary();
    CCursorRange::two(
        geometry.cursor(primary.anchor),
        geometry.cursor(primary.head),
    )
}

pub(crate) fn publish(
    ui: &Ui,
    response: &Response,
    geometry: &Geometry,
    buffer: &Buffer,
    name: &str,
) {
    let text = geometry.visible_text();
    response.widget_info(|| WidgetInfo::text_edit(ui.is_enabled(), text, text, name));
    let layer = ui.ctx().layer_transform_to_global(ui.layer_id());
    let place = egui::emath::TSTransform::from_translation(geometry.origin.to_vec2());
    accesskit_text::update_accesskit_for_text_widget(
        ui.ctx(),
        response.id,
        Some(cursors(geometry, buffer)),
        layer.unwrap_or_default() * place,
        geometry.galley(),
    );
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(Role::MultilineTextInput);
        node.set_label(name);
        node.clear_placeholder();
        let carets = buffer.selections().all().len();
        if carets > 1 {
            node.set_description(format!("{carets} carets"));
        }
        node.add_action(Action::SetTextSelection);
        node.add_action(Action::SetValue);
    });
}

/// Returns whether it was a request to this editor.
pub(crate) fn apply(
    response: &Response,
    event: &Event,
    geometry: &Geometry,
    buffer: &mut Buffer,
) -> bool {
    let Event::AccessKitActionRequest(ActionRequest {
        action,
        target_node,
        data,
        ..
    }) = event
    else {
        return false;
    };
    if *target_node != response.id.accesskit_id() {
        return false;
    }
    match (action, data) {
        (Action::SetValue, Some(ActionData::Value(text))) => buffer.replace_document(text).is_ok(),
        (Action::SetTextSelection, _) => {
            let mut cursors = cursors(geometry, buffer);
            let os = OperatingSystem::default();
            if !cursors.on_event(os, event, geometry.galley(), response.id) {
                return false;
            }
            let byte = |cursor: egui::text::CCursor| geometry.byte_of(cursor.index.0);
            let (Some(anchor), Some(head)) = (byte(cursors.secondary), byte(cursors.primary))
            else {
                return false;
            };
            let selected = buffer.set_selections(vec![Selection { anchor, head }], 0);
            response.request_focus();
            selected.is_ok()
        }
        _ => false,
    }
}
