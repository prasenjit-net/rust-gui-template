use crate::text::{Buffer, Composition, EditError, Selection};

#[test]
fn what_is_being_composed_does_not_touch_the_text() {
    let mut buffer = Buffer::new("é original".into());
    let mut composition = Composition::begin(&buffer);
    composition.update("候補".into());
    composition.update("確定".into());
    assert_eq!(composition.preedit(), "確定");
    assert!(!composition.commit(&mut buffer, "").unwrap());
    assert_eq!(buffer.text(), "é original");
    assert_eq!(buffer.revision(), 0);
    assert!(!buffer.is_dirty() && !buffer.can_undo());
}

#[test]
fn a_composition_ends_when_the_text_or_a_caret_changes() {
    for edited in [false, true] {
        let mut buffer = Buffer::new("abc".into());
        let composition = Composition::begin(&buffer);
        if edited {
            buffer.replace_document("different").unwrap();
            buffer.undo();
        } else {
            buffer.set_selections(vec![Selection::caret(1)], 0).unwrap();
        }
        let result = composition.commit(&mut buffer, "漢");
        assert_eq!(result, Err(EditError::StaleComposition));
        assert_eq!(buffer.text(), "abc");
    }
}
