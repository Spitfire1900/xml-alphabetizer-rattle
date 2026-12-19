//! The parsed document: elements, their attributes and their text.

/// One attribute of an element.
pub struct Attribute {
    /// The name as written, such as `xml:lang`.
    pub name: String,
    /// The name with its namespace expanded, as lxml spells it: `{uri}local`, or just `local`.
    pub key: String,
    pub value: String,
}

/// An element, without the comments and processing instructions that it held.
pub struct Element {
    /// The name as written, such as `p:item`.
    pub name: String,
    /// The name with its namespace expanded, as lxml spells it: `{uri}local`, or just `local`.
    pub key: String,
    /// The namespaces this element declares that its parent did not already have in scope,
    /// as (prefix, uri) in the order written. The default namespace has the prefix "".
    pub namespaces: Vec<(String, String)>,
    pub attributes: Vec<Attribute>,
    pub children: Vec<Element>,
    /// The element's own text, from all of its text and CDATA pieces, joined.
    pub text: String,
}

impl Element {
    /// An element with this name and nothing in it, outside any namespace.
    pub fn new(name: &str) -> Element {
        Element {
            name: name.to_string(),
            key: name.to_string(),
            namespaces: Vec::new(),
            attributes: Vec::new(),
            children: Vec::new(),
            text: String::new(),
        }
    }

    /// The value of the attribute whose expanded name is `key`, if it has one.
    pub fn get(&self, key: &str) -> Option<&str> {
        for attribute in &self.attributes {
            if attribute.key == key {
                return Some(&attribute.value);
            }
        }
        None
    }
}
