//! Typing into an ordinary cell lists the column's entries that contain the typed text. The list
//! only suggests: Enter keeps the typed text until Up or Down picks an entry.

use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use serde_json::json;

use crate::common::{self, Harness};

/// A1:A4 filled, A5 active.
fn harness() -> Harness {
    let mut session = Session::new();
    session.new_workbook();
    session.execute("range.setValues", json!({"range": "A1", "values": [["Pineapple"], ["Apple pie"], ["Apple juice"], ["Pear"]]})).unwrap();
    session.execute("selection.set", json!({"cell": "A5"})).unwrap();
    common::harness_with(common::builder().with_size(egui::vec2(1200.0, 800.0)), common::app(session), 4)
}

fn key(h: &mut Harness, key: Key) {
    for pressed in [true, false] {
        h.input_mut().events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
    }
    h.run_steps(2);
}

fn text(h: &mut Harness, t: &str) {
    h.input_mut().events.push(Event::Text(t.into()));
    h.run_steps(2);
}

fn value(h: &Harness, a: &str) -> String {
    h.state().session.active().unwrap().wb.active().unwrap().value(CellRef::parse(a).unwrap()).display()
}

fn list_open(h: &Harness) -> bool {
    h.state().editor.as_ref().is_some_and(|e| e.list_open())
}

#[test]
fn arrows_pick_an_entry_containing_the_typed_text() {
    let mut h = harness();
    text(&mut h, "app");
    for entry in ["Apple juice", "Apple pie", "Pineapple"] {
        assert!(h.query_by_label(entry).is_some(), "{entry} contains the text");
    }
    assert!(h.query_by_label("Pear").is_none());
    key(&mut h, Key::ArrowDown);
    key(&mut h, Key::ArrowDown);
    let live = h.get_by_label("Apple pie").accesskit_node().live();
    assert_eq!(live, egui::accesskit::Live::Polite, "the picked entry is announced");
    if let Ok(path) = std::env::var("GRIDCRAFT_COLUMN_LIST_SCREENSHOT") {
        h.render().unwrap().save(path).unwrap();
    }
    key(&mut h, Key::Enter);
    assert_eq!(value(&h, "A5"), "Apple pie");
}

#[test]
fn enter_without_picking_keeps_the_typed_text() {
    let mut h = harness();
    text(&mut h, "app");
    assert!(list_open(&h));
    key(&mut h, Key::Enter);
    assert_eq!(value(&h, "A5"), "app");
}

#[test]
fn a_picked_entry_replaces_the_inline_proposal() {
    let mut h = harness();
    text(&mut h, "pi");
    assert_eq!(h.state().editor.as_ref().and_then(|e| e.completion.clone()).as_deref(), Some("Pineapple"));
    key(&mut h, Key::ArrowUp);
    key(&mut h, Key::Enter);
    assert_eq!(value(&h, "A5"), "Apple pie", "the last entry of the list, not the proposal");
}

#[test]
fn clicking_an_entry_enters_it() {
    let mut h = harness();
    text(&mut h, "app");
    h.get_by_label("Pineapple").click();
    h.run_steps(3);
    assert!(h.state().editor.is_none());
    assert_eq!(value(&h, "A5"), "Pineapple");
}

#[test]
fn escape_hides_the_list_and_down_then_leaves_the_cell() {
    let mut h = harness();
    text(&mut h, "app");
    key(&mut h, Key::Escape);
    assert!(h.state().editor.is_some() && !list_open(&h));
    key(&mut h, Key::ArrowDown);
    assert!(h.state().editor.is_none(), "with no list, Down enters the text as before");
    assert_eq!(value(&h, "A5"), "app");
}

#[test]
fn the_list_can_be_turned_off() {
    let mut h = harness();
    h.state_mut().run("options.autoCompleteList", json!({"on": false})).unwrap();
    text(&mut h, "app");
    assert!(h.state().editor.is_some() && !list_open(&h));
}
