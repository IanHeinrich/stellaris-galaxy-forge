//! Which tables a writer looks through for the rows that name something. Such a search passes over
//! a row it finds no name in before it is parsed, so one that can't be read goes unnoticed, and
//! `ops::relies` holds the op to a list of every table it searched.

use std::cell::Cell;

use crate::validate::links::{Table, Tables};

thread_local! {
    static SEARCHED: Cell<Tables> = const { Cell::new(Tables::of(&[])) };
}

/// Note that `table` is being looked through.
pub(crate) fn note(table: Table) {
    SEARCHED.set(SEARCHED.get().and(Tables::of(&[table])));
}

/// What `work` gives, with the tables it looked through.
pub(crate) fn during<T>(work: impl FnOnce() -> T) -> (T, Tables) {
    let outer = SEARCHED.take();
    let done = work();
    (done, SEARCHED.replace(outer))
}
