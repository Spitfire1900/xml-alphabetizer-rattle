//! Tests for the parser, the sorter and the writer, ported from tests/test_sorter.py.

use crate::parse;
use crate::sort_document;
use crate::sort_element;
use crate::AttributeOrder;
use crate::SortOptions;

fn options(min_depth: i64, sort_attribute: &str, attribute_order: AttributeOrder) -> SortOptions {
    SortOptions {
        min_depth,
        sort_attribute: sort_attribute.to_string(),
        attribute_order,
    }
}

/// Sort an XML string and return it on one line, as the Python tests' `run` does.
fn run(xml: &str, options: &SortOptions) -> String {
    let mut root = parse(xml.as_bytes()).unwrap();
    sort_element(&mut root, options, 0);
    let mut flat = String::new();
    for line in crate::to_string(&root).lines() {
        flat.push_str(line.trim_start());
    }
    flat
}

fn sorted(xml: &str) -> String {
    run(xml, &SortOptions::new())
}

fn pretty(xml: &str, options: &SortOptions) -> String {
    sort_document(xml.as_bytes(), options).unwrap()
}

fn error(xml: &str) -> String {
    match parse(xml.as_bytes()) {
        Ok(_) => String::new(),
        Err(error) => error.message,
    }
}

#[test]
fn sorts_by_tag_at_every_depth() {
    assert_eq!(sorted("<r><b><d/><c/></b><a/></r>"), "<r><a/><b><c/><d/></b></r>");
}

#[test]
fn min_depth_keeps_upper_elements() {
    let settings = options(1, "", AttributeOrder::None);
    assert_eq!(run("<r><b><d/><c/></b><a/></r>", &settings), "<r><b><c/><d/></b><a/></r>");
}

#[test]
fn attribute_value_replaces_tag() {
    let settings = options(0, "k", AttributeOrder::None);
    assert_eq!(
        run("<r><a k=\"2\"/><b k=\"1\"/><c/></r>", &settings),
        "<r><b k=\"1\"/><a k=\"2\"/><c/></r>"
    );
}

#[test]
fn case_is_secondary() {
    assert_eq!(sorted("<r><B/><a/><b/></r>"), "<r><a/><b/><B/></r>");
}

#[test]
fn keeps_leaf_text_drops_comments() {
    assert_eq!(sorted("<r><a>x<!--c-->y</a></r>"), "<r><a>xy</a></r>");
}

#[test]
fn keeps_namespace_prefixes() {
    assert_eq!(
        sorted("<p:r xmlns:p=\"urn:x\"><p:b/><p:a/></p:r>"),
        "<p:r xmlns:p=\"urn:x\"><p:a/><p:b/></p:r>"
    );
}

#[test]
fn attribute_order_none() {
    let settings = options(0, "", AttributeOrder::None);
    assert_eq!(run("<r b=\"1\" c=\"2\" a=\"3\"/>", &settings), "<r b=\"1\" c=\"2\" a=\"3\"/>");
}

#[test]
fn attribute_order_ascending() {
    let settings = options(0, "", AttributeOrder::Ascending);
    assert_eq!(run("<r b=\"1\" c=\"2\" a=\"3\"/>", &settings), "<r a=\"3\" b=\"1\" c=\"2\"/>");
}

#[test]
fn attribute_order_descending() {
    let settings = options(0, "", AttributeOrder::Descending);
    assert_eq!(run("<r b=\"1\" c=\"2\" a=\"3\"/>", &settings), "<r c=\"2\" b=\"1\" a=\"3\"/>");
}

#[test]
fn writes_indented_output_without_declaration() {
    let xml = "<?xml version=\"1.0\"?>\n<r>\n <b/>\n <a/>\n</r>\n";
    assert_eq!(pretty(xml, &SortOptions::new()), "<r>\n  <a/>\n  <b/>\n</r>\n");
}

// The cases below were checked against lxml 6.

#[test]
fn escapes_as_libxml2_does() {
    let xml = "<r a=\"x&#10;y&#9;z&#13;\" b=\"&lt;&gt;&amp;&quot;&apos;\u{e9}\">\
               <c>a&lt;b&gt;c&amp;d\"'\u{e9}&#13;</c></r>";
    assert_eq!(
        pretty(xml, &SortOptions::new()),
        "<r a=\"x&#10;y&#9;z&#13;\" b=\"&lt;&gt;&amp;&quot;'\u{e9}\">\n  \
         <c>a&lt;b&gt;c&amp;d\"'\u{e9}&#13;</c>\n</r>\n"
    );
}

#[test]
fn normalizes_white_space_in_attributes() {
    assert_eq!(pretty("<r a=\"x\ny\tz\"/>", &SortOptions::new()), "<r a=\"x y z\"/>\n");
}

#[test]
fn sorts_by_expanded_names_and_drops_redundant_declarations() {
    let settings = options(0, "", AttributeOrder::Ascending);
    let xml = "<r xmlns=\"urn:d\" xmlns:p=\"urn:p\"><p:b xmlns:p=\"urn:p\"/>\
               <a xmlns:q=\"urn:q\" q:z=\"1\" b=\"2\"/></r>";
    assert_eq!(
        pretty(xml, &settings),
        "<r xmlns=\"urn:d\" xmlns:p=\"urn:p\">\n  <a xmlns:q=\"urn:q\" b=\"2\" q:z=\"1\"/>\n  \
         <p:b/>\n</r>\n"
    );
}

#[test]
fn keeps_a_prefix_bound_again() {
    let xml = "<r xmlns:p=\"urn:p\"><b p:x=\"1\"/><p:a/><c xmlns:p=\"urn:other\"><p:a/></c></r>";
    assert_eq!(
        pretty(xml, &SortOptions::new()),
        "<r xmlns:p=\"urn:p\">\n  <b p:x=\"1\"/>\n  <c xmlns:p=\"urn:other\">\n    <p:a/>\n  \
         </c>\n  <p:a/>\n</r>\n"
    );
}

#[test]
fn reads_cdata_and_drops_blank_text() {
    assert_eq!(
        pretty("<r><a><![CDATA[x<y]]></a><b>  </b><c> t </c></r>", &SortOptions::new()),
        "<r>\n  <a>x&lt;y</a>\n  <b/>\n  <c> t </c>\n</r>\n"
    );
}

#[test]
fn drops_text_mixed_with_elements() {
    assert_eq!(
        pretty("<r><a>x<b/>y</a></r>", &SortOptions::new()),
        "<r>\n  <a>\n    <b/>\n  </a>\n</r>\n"
    );
}

#[test]
fn sorts_the_xml_namespace_by_its_uri() {
    let settings = options(0, "", AttributeOrder::Ascending);
    assert_eq!(pretty("<r xml:lang=\"en\" a=\"1\"/>", &settings), "<r a=\"1\" xml:lang=\"en\"/>\n");
}

#[test]
fn expands_internal_entities() {
    let xml = "<!DOCTYPE r [<!ENTITY e \"ee\">]><r>&e;</r>";
    assert_eq!(pretty(xml, &SortOptions::new()), "<r>ee</r>\n");
}

#[test]
fn normalizes_line_endings() {
    assert_eq!(pretty("<r>\r\nx\r\n</r>", &SortOptions::new()), "<r>\nx\n</r>\n");
}

#[test]
fn reads_latin_1() {
    let xml = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><r>\xe9</r>";
    assert_eq!(sort_document(xml, &SortOptions::new()).unwrap(), "<r>\u{e9}</r>\n");
}

#[test]
fn folds_case_beyond_ascii() {
    // casefold: "ß" is "ss", so it sorts after "sr" and before "st".
    assert_eq!(sorted("<r><st/><\u{df}/><sr/></r>"), "<r><sr/><\u{df}/><st/></r>");
}

#[test]
fn rejects_malformed_documents() {
    assert_eq!(error("<r><p:a/></r>"), "Namespace prefix p on a is not defined");
    assert_eq!(error("<r a=\"1\" a=\"2\"/>"), "Attribute a redefined");
    assert_eq!(error("<r>&nbsp;</r>"), "Entity 'nbsp' not defined");
    assert_eq!(error("<r>"), "Premature end of data in tag r");
    assert_eq!(error("<r/><s/>"), "Extra content at the end of the document");
    assert_eq!(error(""), "Document is empty");
    assert_eq!(error("x<r/>"), "Start tag expected, '<' not found");
    assert_eq!(error("<r></s>"), "Opening and ending tag mismatch: r and s");
    assert_eq!(error("<r>\u{1}</r>"), "Char 0x1 out of allowed range");
    assert_eq!(error("<r><!-- a -- b --></r>"), "Double hyphen within comment");
}

#[test]
fn reports_where_an_error_is() {
    let failure = parse(b"<r>\n  <a>\n</r>").err().unwrap();
    assert_eq!(failure.line, 3);
    assert_eq!(failure.column, 5);
}

#[test]
fn limits_depth() {
    let mut xml = String::new();
    for _ in 0..300 {
        xml.push_str("<a>");
    }
    assert_eq!(
        error(&xml),
        "Excessive depth in document: 256 use XML_PARSE_HUGE option"
    );
}
