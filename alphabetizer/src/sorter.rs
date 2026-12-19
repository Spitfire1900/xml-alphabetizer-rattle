//! Sort XML elements and attributes.
//!
//! Changed December 2026: ported to Rattle from the Python port of XMLSorter/XmlSort.cs in
//! https://github.com/jafin/XML-Sorter, a fork of XML Alphabetizer by Matt Heidenreich.
//! Licensed under CPOL 1.02 (see LICENSE.txt).

use crate::tree::Attribute;
use crate::tree::Element;

/// How to order each element's attributes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AttributeOrder {
    None,
    Ascending,
    Descending,
}

/// The settings chosen by the user.
pub struct SortOptions {
    /// Only elements deeper than this are reordered (the root is 0).
    pub min_depth: i64,
    /// Order elements by this attribute's value, when they have it.
    pub sort_attribute: String,
    /// How to order the attributes within each element.
    pub attribute_order: AttributeOrder,
}

impl SortOptions {
    pub fn new() -> SortOptions {
        SortOptions {
            min_depth: 0,
            sort_attribute: String::new(),
            attribute_order: AttributeOrder::None,
        }
    }
}

/// Sort `element` and everything inside it, in place. The root is at depth 0.
///
/// Like the original, an element that has child elements loses its own text, and an
/// element whose text is blank loses that text.
pub fn sort_element(element: &mut Element, options: &SortOptions, depth: i64) {
    let child_depth = depth.saturating_add(1);
    for child in element.children.iter_mut() {
        sort_element(child, options, child_depth);
    }
    // Leaving equal keys out leaves the children in their original order.
    if child_depth > options.min_depth {
        let attribute = options.sort_attribute.as_str();
        element
            .children
            .sort_by_cached_key(|child| collation_key(sort_name(child, attribute)));
    }

    order_attributes(&mut element.attributes, options.attribute_order);
    if !element.children.is_empty() || element.text.trim().is_empty() {
        element.text.clear();
    }
}

/// Return the chosen attribute's value, or the expanded tag if it is not there.
fn sort_name<'a>(element: &'a Element, sort_attribute: &str) -> &'a str {
    if !sort_attribute.is_empty() {
        if let Some(value) = element.get(sort_attribute) {
            return value;
        }
    }
    &element.key
}

/// Approximate .NET ordering: ignore case, then put lowercase first ("b" before "B").
pub fn collation_key(text: &str) -> (String, String) {
    (case_fold(text), swap_case(text))
}

fn order_attributes(attributes: &mut Vec<Attribute>, order: AttributeOrder) {
    if order == AttributeOrder::None {
        return;
    }
    let mut keyed: Vec<((String, String), Attribute)> = Vec::new();
    for attribute in attributes.drain(..) {
        keyed.push((collation_key(&attribute.key), attribute));
    }
    // A stable sort either way, so equal keys keep their order, as Python's reverse=True does.
    if order == AttributeOrder::Descending {
        keyed.sort_by(|left, right| right.0.cmp(&left.0));
    } else {
        keyed.sort_by(|left, right| left.0.cmp(&right.0));
    }
    for (_, attribute) in keyed {
        attributes.push(attribute);
    }
}

/// Like Python's `str.casefold`: Unicode's lowercase, plus the foldings that differ from it.
fn case_fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii() {
            folded.push(c.to_ascii_lowercase());
            continue;
        }
        match special_fold(c) {
            Some(replacement) => folded.push_str(replacement),
            None => {
                for lower in c.to_lowercase() {
                    match special_fold(lower) {
                        Some(replacement) => folded.push_str(replacement),
                        None => folded.push(lower),
                    }
                }
            }
        }
    }
    folded
}

/// The common case foldings where lowercase is not enough.
fn special_fold(c: char) -> Option<&'static str> {
    let folded = match c {
        'ß' | 'ẞ' => "ss",
        'ς' => "σ",
        'ſ' => "s",
        'ϐ' => "β",
        'ϑ' => "θ",
        'ϕ' => "φ",
        'ϖ' => "π",
        'ϰ' => "κ",
        'ϱ' => "ρ",
        'ϵ' => "ε",
        'ẛ' => "ṡ",
        '\u{1FBE}' => "ι",
        'ﬀ' => "ff",
        'ﬁ' => "fi",
        'ﬂ' => "fl",
        'ﬃ' => "ffi",
        'ﬄ' => "ffl",
        'ﬅ' | 'ﬆ' => "st",
        _ => return None,
    };
    Some(folded)
}

/// Like Python's `str.swapcase`.
fn swap_case(text: &str) -> String {
    let mut swapped = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii() {
            if c.is_ascii_uppercase() {
                swapped.push(c.to_ascii_lowercase());
            } else {
                swapped.push(c.to_ascii_uppercase());
            }
        } else if c.is_uppercase() {
            for other in c.to_lowercase() {
                swapped.push(other);
            }
        } else if c.is_lowercase() {
            for other in c.to_uppercase() {
                swapped.push(other);
            }
        } else {
            swapped.push(c);
        }
    }
    swapped
}
