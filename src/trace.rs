//! Tracing rendered Markdown back to the source document.

use crate::model::SourceLocation;

/// Markdown plus the source position of each contiguous run of it.
///
/// Produced by [`to_markdown_traced`](crate::to_markdown_traced) and
/// [`to_markdown_bytes_traced`](crate::to_markdown_bytes_traced). Every
/// segment maps a byte and line range of [`markdown`](Self::markdown) to the
/// part, slide, or sheet it came from.
#[derive(Debug, Clone, Default)]
pub struct TracedMarkdown {
    /// The rendered Markdown.
    pub markdown: String,
    /// Rendered runs in output order. Their ranges do not overlap, and the
    /// blank lines separating two runs belong to neither.
    pub segments: Vec<MarkdownSegment>,
}

/// One rendered run of Markdown and the source location it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownSegment {
    /// Where this run came from.
    pub location: SourceLocation,
    /// Byte offset the run starts at in [`TracedMarkdown::markdown`].
    pub start: usize,
    /// Byte offset one past the run's last byte.
    pub end: usize,
    /// 1-based first line of the run.
    pub start_line: usize,
    /// 1-based last line of the run.
    pub end_line: usize,
}

impl TracedMarkdown {
    /// The source location of the Markdown byte at `offset`, when `offset`
    /// falls inside a traced run.
    pub fn location_at(&self, offset: usize) -> Option<&SourceLocation> {
        self.segments
            .iter()
            .find(|segment| segment.start <= offset && offset < segment.end)
            .map(|segment| &segment.location)
    }

    /// The source location of the 1-based line `line`, when `line` falls
    /// inside a traced run.
    pub fn location_at_line(&self, line: usize) -> Option<&SourceLocation> {
        self.segments
            .iter()
            .find(|segment| segment.start_line <= line && line <= segment.end_line)
            .map(|segment| &segment.location)
    }
}
