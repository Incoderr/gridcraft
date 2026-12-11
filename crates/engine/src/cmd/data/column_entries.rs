//! The text entries already in a column, searched as the user types into one of its cells.

use std::collections::HashSet;

use super::{CellRef, Json, LIST_MATCH_CAP, ListSource, Result, Session, Value, Workbook, cell_param, json, search_fold, str_param};

/// Rows read above the cell, and again below it.
const COLUMN_ENTRY_ROWS: u32 = 5_000;

/// The distinct text entries of the filled cells directly above and below `at` (up to the first
/// empty cell, as AutoComplete reads them), nearest first above and then below. Spellings that
/// differ only in case are one entry. Text that would not be entered as the same text when typed
/// (`=x`, a number kept as text) is left out.
pub fn column_entries(wb: &Workbook, sheet: usize, at: CellRef) -> ListSource {
    let mut out = ListSource::default();
    let Some(sh) = wb.sheet(sheet) else { return out };
    let mut seen = HashSet::new();
    // Adds the entry of `row`; false at an empty cell, where the column's data ends.
    let mut read = |row: u32| -> bool {
        match sh.value(CellRef::new(row, at.col)) {
            Value::Empty => return false,
            Value::Text(t)
                if seen.insert(t.to_lowercase()) && !t.trim().is_empty() && !crate::display::text_needs_quote_prefix(&t, wb.date_system) =>
            {
                out.items.push(t.to_string());
            }
            _ => {}
        }
        true
    };
    let limit = COLUMN_ENTRY_ROWS as usize;
    let above = (0..at.row).rev().take(limit).take_while(|&r| read(r)).count();
    let below = (at.row.saturating_add(1)..gridcraft_core::MAX_ROWS).take(limit).take_while(|&r| read(r)).count();
    out.truncated = above == limit || below == limit;
    out
}

/// Indices of the entries (folded with [`search_fold`]) that contain `typed` anywhere, at most
/// [`LIST_MATCH_CAP`]: the ones starting with it first, each group in the order given. An entry
/// equal to `typed` is left out, and text without a letter (a number, a date) finds nothing.
pub fn search_column_entries(folded: &[String], typed: &str) -> Vec<usize> {
    let term = search_fold(typed.trim());
    if !term.chars().any(char::is_alphabetic) {
        return vec![];
    }
    let (mut first, mut rest) = (vec![], vec![]);
    for (i, f) in folded.iter().enumerate() {
        if *f == term {
            continue;
        }
        if f.starts_with(&term) {
            first.push(i);
        } else if f.contains(&term) {
            rest.push(i);
        }
    }
    first.append(&mut rest);
    first.truncate(LIST_MATCH_CAP);
    first
}

/// `data.columnEntries`: what the list under a cell being typed into offers for `search`.
pub(super) fn column_entries_cmd(s: &mut Session, p: &Json) -> Result<Json> {
    let d = s.doc()?;
    let at = cell_param(s, p, "cell")?.unwrap_or(d.selection.active);
    let ListSource { items, truncated } = column_entries(&d.wb, d.wb.active_sheet(), at);
    let Some(search) = str_param(p, "search") else { return Ok(json!({"items": items, "truncated": truncated})) };
    let folded: Vec<String> = items.iter().map(|i| search_fold(i)).collect();
    let found: Vec<&String> = search_column_entries(&folded, search).into_iter().filter_map(|i| items.get(i)).collect();
    Ok(json!({"items": found, "truncated": truncated}))
}
