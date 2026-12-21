//! A small Markdown-to-terminal renderer for the preview pane. It is pure: text
//! in, styled lines out. It covers the constructs an Anytype note usually uses:
//! headings, bullet and numbered lists, block quotes, fenced code, rules, and
//! inline bold, italic, code and links. Anything else is shown as plain text.

mod blocks;
mod inline;
mod styles;
#[cfg(test)]
mod tests;

pub use blocks::body_without_title_and_description;
pub use blocks::render;
pub use inline::inline;
use styles::*;
