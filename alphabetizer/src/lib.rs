//! Sort the elements and attributes of an XML document alphabetically.
//!
//! Changed December 2026: ported to Rattle from the Python port of XMLSorter/XmlSort.cs in
//! https://github.com/jafin/XML-Sorter, a fork of XML Alphabetizer by Matt Heidenreich.
//! Licensed under CPOL 1.02 (see LICENSE.txt).

pub mod sorter;
pub mod tree;
pub mod writer;
pub mod xml;

#[cfg(test)]
mod tests;

pub use sorter::sort_element;
pub use sorter::AttributeOrder;
pub use sorter::SortOptions;
pub use tree::Attribute;
pub use tree::Element;
pub use writer::to_string;
pub use xml::parse;
pub use xml::ParseError;

/// Parse `bytes` as an XML document, sort it and return it as indented text.
pub fn sort_document(bytes: &[u8], options: &SortOptions) -> Result<String, ParseError> {
    let mut root = parse(bytes)?;
    sort_element(&mut root, options, 0);
    Ok(to_string(&root))
}
