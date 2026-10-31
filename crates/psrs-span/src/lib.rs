use std::{fmt, sync::Arc};

mod catalogue;
pub use catalogue::{SourceCatalogue, SourceLocation};
mod integer;
pub use integer::IntegerLiteral;

/// An opaque source-file identity within a compilation. It carries no resolved
/// declaration or type information. Producers assign it when file-local ranges
/// enter a representation shared by several source files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId(pub u32);

/// A half-open byte range, optionally qualified by its original source file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextRange {
    pub start: u32,
    pub end: u32,
    source: Option<SourceId>,
}

impl TextRange {
    pub const fn new(start: u32, end: u32) -> Self {
        Self {
            start,
            end,
            source: None,
        }
    }

    /// Retain an already qualified origin when a range is moved or inlined.
    pub const fn in_source(mut self, source: SourceId) -> Self {
        if self.source.is_none() {
            self.source = Some(source);
        }
        self
    }

    pub const fn source(self) -> Option<SourceId> {
        self.source
    }

    pub const fn empty(at: u32) -> Self {
        Self::new(at, at)
    }

    pub const fn len(self) -> u32 {
        self.end - self.start
    }

    pub const fn is_empty(self) -> bool {
        self.start == self.end
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spanned<T> {
    pub value: T,
    pub span: TextRange,
}

impl<T> Spanned<T> {
    pub const fn new(value: T, span: TextRange) -> Self {
        Self { value, span }
    }
}

/// Source text plus a line index used to turn byte offsets into human locations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceFile {
    name: Arc<str>,
    text: Arc<str>,
    line_starts: Vec<u32>,
}

impl SourceFile {
    pub fn new(name: impl Into<Arc<str>>, text: impl Into<Arc<str>>) -> Self {
        let text = text.into();
        assert!(
            text.len() <= u32::MAX as usize,
            "source files are limited to 4 GiB"
        );
        let mut line_starts = vec![0];
        for (offset, byte) in text.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push((offset + 1) as u32);
            }
        }
        Self {
            name: name.into(),
            text,
            line_starts,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns one-based (line, Unicode scalar column) for a byte offset.
    pub fn line_column(&self, offset: u32) -> (usize, usize) {
        let offset = offset.min(self.text.len() as u32);
        let line_index = self
            .line_starts
            .partition_point(|start| *start <= offset)
            .saturating_sub(1);
        let line_start = self.line_starts[line_index] as usize;
        let prefix = &self.text[line_start..offset as usize];
        (line_index + 1, prefix.chars().count() + 1)
    }

    pub fn line_start(&self, one_based_line: usize) -> Option<u32> {
        self.line_starts
            .get(one_based_line.checked_sub(1)?)
            .copied()
    }
}

/// Runs `work` where a nested expression spine cannot exhaust the native stack.
///
/// Fixity resolution rebuilds a flat operator chain as a nested application or
/// operator spine. Walks, clones, and equality of that spine follow the source
/// length. Each recursive entry checks the remaining stack and continues on a
/// fresh heap segment before the platform stack is exhausted. The red zone
/// covers one walker frame and the unguarded callees that run before the next
/// entry.
#[inline(never)]
pub fn with_sufficient_stack<R>(work: impl FnOnce() -> R) -> R {
    stacker::maybe_grow(256 * 1024, 8 * 1024 * 1024, work)
}

impl fmt::Display for TextRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deep_expression_walk_grows_onto_a_heap_stack() {
        fn descend(depth: usize) -> usize {
            with_sufficient_stack(|| {
                let padding = std::hint::black_box([depth as u8; 24 * 1024]);
                let here = usize::from(padding[depth % padding.len()]);
                if depth == 0 {
                    here
                } else {
                    here + descend(depth - 1)
                }
            })
        }

        let depth = 300;
        let expected = (0..=depth).map(|value| value % 256).sum();
        assert_eq!(descend(depth), expected);
    }

    #[test]
    fn maps_byte_offsets_to_unicode_columns() {
        let source = SourceFile::new("test", "α\nxyz");
        assert_eq!(source.line_column(2), (1, 2));
        assert_eq!(source.line_column(4), (2, 2));
    }
    #[test]
    fn qualification_keeps_the_original_file_when_ranges_move() {
        let original = TextRange::new(12, 27).in_source(SourceId(3));
        assert_eq!(original.in_source(SourceId(9)), original);
        assert_eq!(original.source(), Some(SourceId(3)));
        assert_ne!(original, TextRange::new(12, 27).in_source(SourceId(9)));
        assert_eq!(TextRange::new(12, 27).source(), None);
    }
}
