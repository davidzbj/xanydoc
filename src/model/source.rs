//! Source provenance: where content in the document model came from.
//!
//! Frontends record positions as far as their container exposes them - a
//! slide index, a worksheet name, or the package part holding the content -
//! so a rendered result can be traced back to the document it was read from.

use std::fmt;

/// Where in the source document a piece of content came from.
///
/// Formats that expose a finer position fill in [`slide`](Self::slide) or
/// [`sheet`](Self::sheet); the rest report only the container in
/// [`part`](Self::part).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct SourceLocation {
    /// The container the content came from: an archive part path
    /// (`word/document.xml`, `ppt/slides/slide1.xml`, `OEBPS/ch01.xhtml`),
    /// an OLE stream (`WordDocument`), or a short container name (`csv`,
    /// `rtf`).
    pub part: String,
    /// 1-based slide index in a presentation.
    pub slide: Option<u32>,
    /// Worksheet name in a spreadsheet.
    pub sheet: Option<String>,
}

impl SourceLocation {
    /// A location naming only its container.
    pub fn new(part: impl Into<String>) -> Self {
        Self { part: part.into(), ..Self::default() }
    }

    /// Set the 1-based slide index.
    pub fn with_slide(mut self, slide: u32) -> Self {
        self.slide = Some(slide);
        self
    }

    /// Set the worksheet name.
    pub fn with_sheet(mut self, sheet: impl Into<String>) -> Self {
        self.sheet = Some(sheet.into());
        self
    }
}

impl fmt::Display for SourceLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(slide) = self.slide {
            return write!(f, "slide {slide}");
        }
        if let Some(sheet) = &self.sheet {
            return write!(f, "sheet {sheet}");
        }
        f.write_str(&self.part)
    }
}

/// A run of top-level blocks that share one source location.
///
/// The run covers `Document::blocks[start]` and every block after it, up to
/// the next span; all of them came from [`location`](Self::location). An empty
/// `Document::sources` means the parser could not determine any source
/// position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSpan {
    /// Index of the first top-level block in the run.
    pub start: usize,
    /// Where that run came from.
    pub location: SourceLocation,
}

/// Record that blocks appended from `start` on come from `location`,
/// replacing a trailing span that starts at the same index.
pub(crate) fn record(sources: &mut Vec<SourceSpan>, start: usize, location: SourceLocation) {
    if let Some(last) = sources.last_mut()
        && last.start == start
    {
        last.location = location;
        return;
    }
    sources.push(SourceSpan { start, location });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_mark_at_the_same_index_replaces_the_location() {
        let mut sources = Vec::new();
        record(&mut sources, 0, SourceLocation::new("first"));
        record(&mut sources, 0, SourceLocation::new("second"));
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].location.part, "second");
    }

    #[test]
    fn marks_accumulate_in_block_order() {
        let mut sources = Vec::new();
        record(&mut sources, 0, SourceLocation::new("a"));
        record(&mut sources, 2, SourceLocation::new("b"));
        assert_eq!(sources.len(), 2);
        assert_eq!(sources[1].start, 2);
    }

    #[test]
    fn display_prefers_the_finest_position() {
        let slide = SourceLocation::new("ppt/slides/slide3.xml").with_slide(3);
        assert_eq!(slide.to_string(), "slide 3");
        let sheet = SourceLocation::new("xl/worksheets/sheet1.xml").with_sheet("Sheet1");
        assert_eq!(sheet.to_string(), "sheet Sheet1");
        assert_eq!(SourceLocation::new("word/document.xml").to_string(), "word/document.xml");
    }
}
