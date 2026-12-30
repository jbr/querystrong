/// Settings for [`QueryStrong::parse_with_options`](crate::QueryStrong::parse_with_options).
///
/// ```
/// use querystrong::{Options, QueryStrong};
///
/// let options = Options::default().with_max_segments(2);
/// let qs = QueryStrong::parse_with_options("a[b]=1&a[c][d]=2", options);
/// assert_eq!(qs.to_string(), "a[b]=1");
/// assert_eq!(qs.errors().unwrap().errors().len(), 1);
/// ```
// Not `Copy`, so that a later option can hold data that isn't.
#[allow(missing_copy_implementations)]
#[derive(Clone, Debug)]
pub struct Options {
    pub(crate) max_segments: usize,
}

impl Options {
    pub(crate) const DEFAULT_MAX_SEGMENTS: usize = 32;

    /// Set the most segments a key can have, counting the one before the first
    /// bracket: `a[b][c]` has three. The default is 32.
    ///
    /// A key with more segments is skipped and reported as an
    /// [`Error::CouldNotParseIndexer`](crate::Error::CouldNotParseIndexer).
    ///
    /// Each segment is a level of nesting in the parsed [`Value`](crate::Value),
    /// and most operations on a `Value`, including dropping it, recurse once per
    /// level. If this is set too high for the stack, untrusted input can
    /// overflow it, which aborts the process. On a 2 MiB stack, that has been
    /// seen at about 130 segments in a debug build and 1,200 in a release build.
    #[must_use]
    pub fn with_max_segments(mut self, max_segments: usize) -> Self {
        self.max_segments = max_segments;
        self
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            max_segments: Self::DEFAULT_MAX_SEGMENTS,
        }
    }
}
