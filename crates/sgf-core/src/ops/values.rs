//! What an op's record keeps of a slot: its whole content, or only the values the op wrote
//! into it.

use crate::Span;
use crate::document::Document;
use crate::overlay::{Anchor, OverlayError};

/// What stood in a slot, or what an op wrote there.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Recorded {
    /// The slot's content; `None` for no slot.
    Slot(Option<Vec<u8>>),
    /// The values to write into what stands there when the record is read. History reads its
    /// records in turn, so those are the bytes the values were taken from.
    Values(Values),
}

impl Recorded {
    /// Put this back at `anchor` as it stood before an op.
    pub fn restore(&self, doc: &mut Document, anchor: Anchor) {
        match self {
            Self::Slot(content) => doc.restore(anchor, content.clone()),
            Self::Values(values) => {
                let written = doc.current(anchor).map(|bytes| values.written(bytes));
                debug_assert!(
                    written.is_ok(),
                    "undo of values with no bytes to write into"
                );
                if let Ok(bytes) = written {
                    doc.restore(anchor, Some(bytes));
                }
            }
        }
    }

    /// Put this at `anchor` as an op wrote it.
    pub fn replay(&self, doc: &mut Document, anchor: Anchor) -> Result<(), OverlayError> {
        match self {
            Self::Slot(Some(bytes)) => doc.replace(anchor, bytes.clone()).map(|_| ()),
            Self::Slot(None) => {
                doc.restore(anchor, None);
                Ok(())
            }
            Self::Values(values) => write_values(doc, anchor, values).map(|_| ()),
        }
    }
}

/// Write `values` into the bytes standing at `anchor`; returns what puts those back.
pub(super) fn write_values(
    doc: &mut Document,
    anchor: Anchor,
    values: &Values,
) -> Result<Recorded, OverlayError> {
    let bytes = doc.current(anchor)?;
    let (written, displaced) = (values.written(bytes), values.displaced(bytes));
    Ok(match doc.replace(anchor, written)? {
        Some(_) => Recorded::Values(displaced),
        None => Recorded::Slot(None),
    })
}

/// New text for some values of a statement, in the order they stand in it. A late save has
/// some 800,000 dated values and each move of the date records them all, so a place is
/// packed into eight bytes.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Values {
    places: Vec<Place>,
    /// The texts one after another.
    text: Vec<u8>,
}

/// Where a value stands in the bytes it is written into, its length there and that of the
/// text written.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Place {
    start: u32,
    was: u16,
    now: u16,
}

impl Place {
    fn span(self) -> Span {
        let start = self.start as usize;
        Span::new(start, start + usize::from(self.was))
    }
}

impl Values {
    pub fn one(span: Span, text: &[u8]) -> Self {
        let mut values = Self::default();
        values.push(span, text);
        values
    }

    /// Write `text`, as short as a number or a date, in place of `span`, which stands after
    /// every value pushed before it.
    pub fn push(&mut self, span: Span, text: &[u8]) {
        let short = |len: usize| u16::try_from(len).expect("a value is a few bytes long");
        self.places.push(Place {
            start: crate::as_u32(span.start),
            was: short(span.len()),
            now: short(text.len()),
        });
        self.text.extend_from_slice(text);
    }

    pub fn is_empty(&self) -> bool {
        self.places.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (Span, &[u8])> {
        let mut rest = &self.text[..];
        self.places.iter().map(move |place| {
            let (text, after) = rest.split_at(usize::from(place.now));
            rest = after;
            (place.span(), text)
        })
    }

    /// The same values, placed from `base` on rather than from 0.
    pub fn relative_to(mut self, base: usize) -> Self {
        for place in &mut self.places {
            place.start -= crate::as_u32(base);
        }
        self
    }

    /// Give back the room left over from pushing.
    pub fn shrink(&mut self) {
        self.places.shrink_to_fit();
        self.text.shrink_to_fit();
    }

    /// How many bytes of the statement the values take the place of.
    fn replaced(&self) -> usize {
        self.places.iter().map(|place| usize::from(place.was)).sum()
    }

    /// `src` with each value written.
    pub fn written(&self, src: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(src.len() + self.text.len() - self.replaced());
        let mut pos = 0;
        for (span, text) in self.iter() {
            out.extend_from_slice(&src[pos..span.start]);
            out.extend_from_slice(text);
            pos = span.end;
        }
        out.extend_from_slice(&src[pos..]);
        out
    }

    /// The values of `src` these take the place of, placed in what [`Self::written`] gives.
    fn displaced(&self, src: &[u8]) -> Self {
        let mut values = Self {
            places: Vec::with_capacity(self.places.len()),
            text: Vec::with_capacity(self.replaced()),
        };
        let (mut read, mut written) = (0, 0);
        for (span, text) in self.iter() {
            let start = written + span.start - read;
            (read, written) = (span.end, start + text.len());
            values.push(Span::new(start, written), span.slice(src));
        }
        values
    }
}
