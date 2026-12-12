//! Information-preserving document model.
//!
//! Only fully resolved content lives here: format frontends resolve style
//! cascades, numbering, and references before constructing these types.
//! A [`Document`] is self-contained - embedded assets carry their bytes, so it
//! stays usable after the source archive is gone.

mod asset;
mod block;
mod inline;
mod link;
mod list;
mod source;
mod style;
mod table;

pub use asset::{Asset, AssetId};
pub use block::Block;
pub use inline::{Inline, checkbox_text, inlines_are_empty, inlines_to_plain_text};
pub use link::{AnchorId, ImageSource, LinkTarget};
pub use list::{List, ListItem, MarkerKind};
pub use source::{SourceLocation, SourceSpan};
pub use style::Style;
pub use table::{Cell, CellSlot, Table, TableKind};

pub(crate) use source::record as record_source;

/// Frontends build grids; consumers read them off [`Table::grid`].
pub(crate) use table::GridBuilder;

/// A parsed document: its body, its notes, and the bytes of everything it
/// embedded.
#[derive(Debug, Clone, Default)]
pub struct Document {
    /// Body content in reading order.
    pub blocks: Vec<Block>,
    /// Note bodies, in the order the document defines them. Text refers to
    /// them by id through [`Inline::NoteRef`].
    pub notes: Vec<Note>,
    /// Every embedded asset, indexed by [`AssetId`].
    pub assets: Vec<Asset>,
    /// Where the top-level blocks came from, in order. Empty when the parser
    /// could not identify any source position.
    pub sources: Vec<SourceSpan>,
}

impl Document {
    /// The source location of the top-level block at `index`, when the parser
    /// recorded one.
    pub fn source_of(&self, index: usize) -> Option<&SourceLocation> {
        self.sources.iter().rev().find(|span| span.start <= index).map(|span| &span.location)
    }

    /// Record that the top-level blocks appended from now on come from
    /// `location`.
    pub fn mark_source(&mut self, location: SourceLocation) {
        source::record(&mut self.sources, self.blocks.len(), location);
    }
}

/// Footnote or endnote body, referenced from text by [`Inline::NoteRef`].
#[derive(Debug, Clone)]
pub struct Note {
    /// Document-scoped id the referencing [`Inline::NoteRef`] carries.
    pub id: String,
    /// Whether the source placed this note on the page or at the end.
    pub kind: NoteKind,
    /// The note's own content.
    pub blocks: Vec<Block>,
}

/// Where the source document places a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteKind {
    /// Placed at the foot of the page that references it.
    Footnote,
    /// Collected at the end of the document or section.
    Endnote,
}
