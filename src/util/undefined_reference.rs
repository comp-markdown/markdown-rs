//! A reference whose label no definition defines.

use crate::unist::Position;
use alloc::string::String;

/// A reference (`[text][label]`, `[label][]` or `[label]`, or an image's)
/// whose label no definition defines, so it is text, not a link.
///
/// Footnote calls and links with a resource (`[text](url)`) are never one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UndefinedReference {
    /// The label as written.
    pub label: String,
    /// Where the label's text is, between its brackets.
    pub position: Position,
}
