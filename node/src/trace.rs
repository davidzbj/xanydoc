//! Traced Markdown: each rendered run and where it came from.

use napi_derive::napi;

use crate::document::SourceLocation;

/// One rendered run of Markdown and the source location it came from.
#[napi(object)]
pub struct MarkdownSegment {
    pub location: SourceLocation,
    /// Byte offset the run starts at in `TracedMarkdown.markdown`.
    pub start: u32,
    /// Byte offset one past the run's last byte.
    pub end: u32,
    /// 1-based first line of the run.
    pub start_line: u32,
    /// 1-based last line of the run.
    pub end_line: u32,
}

/// Markdown plus the source position of each contiguous run of it.
#[napi(object)]
pub struct TracedMarkdown {
    pub markdown: String,
    /// Rendered runs in output order. Their ranges do not overlap, and the
    /// blank lines separating two runs belong to neither.
    pub segments: Vec<MarkdownSegment>,
}

impl From<anydoc::MarkdownSegment> for MarkdownSegment {
    fn from(segment: anydoc::MarkdownSegment) -> Self {
        MarkdownSegment {
            location: segment.location.into(),
            start: segment.start as u32,
            end: segment.end as u32,
            start_line: segment.start_line as u32,
            end_line: segment.end_line as u32,
        }
    }
}

impl From<anydoc::TracedMarkdown> for TracedMarkdown {
    fn from(traced: anydoc::TracedMarkdown) -> Self {
        TracedMarkdown {
            markdown: traced.markdown,
            segments: traced.segments.into_iter().map(MarkdownSegment::from).collect(),
        }
    }
}
