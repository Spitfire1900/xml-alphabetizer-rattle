//! The command line in place of the Tkinter window.
//!
//! Changed December 2026: ported to Rattle from the Python port of XMLSorter/Form1.cs in
//! https://github.com/jafin/XML-Sorter, a fork of XML Alphabetizer by Matt Heidenreich.
//! Licensed under CPOL 1.02 (see LICENSE.txt).

use alphabetizer::sort_document;
use alphabetizer::AttributeOrder;
use alphabetizer::SortOptions;
use std::io::ErrorKind;
use std::path::Path;
use std::process::ExitCode;

const RESULT_FILE: &str = "result.xml";

const USAGE: &str = "\
usage: xml-alphabetizer [OPTIONS] SOURCE

Sort the elements and attributes of an XML file alphabetically. The result is
printed and also written to result.xml in the current folder, replacing it.

options:
  -d, --min-depth N          minimum tree depth to apply sort at (default 0)
  -a, --sort-attribute NAME  sort elements by this attribute's value when they have it
  -o, --attribute-order ORDER
                             sort attributes: none, ascending or descending (default none)
  -h, --help                 show this help
";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(Failure::Usage(message)) => {
            eprintln!("xml-alphabetizer: {message}");
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
        Err(Failure::Dialog(title, message)) => {
            eprintln!("{title}: {message}");
            ExitCode::FAILURE
        }
        Err(Failure::Help) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
    }
}

enum Failure {
    Help,
    Usage(String),
    /// The title and the text of the message box that the window would show.
    Dialog(&'static str, String),
}

/// What the window's Generate button does: sort the source, save the result and return it.
fn run(arguments: &[String]) -> Result<String, Failure> {
    let mut source: Option<String> = None;
    let mut min_depth = "0".to_string();
    let mut sort_attribute = String::new();
    let mut order = "none".to_string();

    let mut i = 0;
    while i < arguments.len() {
        let argument = arguments[i].as_str();
        let (flag, inline) = match argument.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value.to_string())),
            _ => (argument, None),
        };
        let target = match flag {
            "-h" | "--help" => return Err(Failure::Help),
            "-d" | "--min-depth" => &mut min_depth,
            "-a" | "--sort-attribute" => &mut sort_attribute,
            "-o" | "--attribute-order" => &mut order,
            "--" => {
                i += 1;
                if i < arguments.len() {
                    set_source(&mut source, &arguments[i])?;
                }
                i += 1;
                continue;
            }
            _ if flag.starts_with('-') && flag.len() > 1 => {
                return Err(Failure::Usage(format!("unknown option {flag}")));
            }
            _ => {
                set_source(&mut source, argument)?;
                i += 1;
                continue;
            }
        };
        match inline {
            Some(value) => *target = value,
            None => {
                i += 1;
                if i >= arguments.len() {
                    return Err(Failure::Usage(format!("{flag} needs a value")));
                }
                *target = arguments[i].clone();
            }
        }
        i += 1;
    }

    let source = source.unwrap_or_default();
    let source = source.trim();
    if source.is_empty() {
        return Err(Failure::Dialog("File Name Error", "Enter a filename!".to_string()));
    }
    let attribute_order = match order.to_ascii_lowercase().as_str() {
        "none" => AttributeOrder::None,
        "ascending" => AttributeOrder::Ascending,
        "descending" => AttributeOrder::Descending,
        _ => return Err(Failure::Usage(format!("unknown attribute order {order}"))),
    };
    let min_depth = match parse_whole_number(&min_depth) {
        Some(depth) => depth,
        None => {
            let message = format!("invalid literal for int() with base 10: '{min_depth}'");
            return Err(Failure::Dialog("Error", message));
        }
    };
    let options = SortOptions {
        min_depth,
        sort_attribute,
        attribute_order,
    };

    let path = with_xml_suffix(source);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let message = format!("File Not Found: No such file or directory: '{path}'");
            return Err(Failure::Dialog("File Not Found Error", message));
        }
        Err(error) => return Err(Failure::Dialog("Error", format!("{error}: '{path}'"))),
    };
    let output = match sort_document(&bytes, &options) {
        Ok(output) => output,
        Err(error) => return Err(Failure::Dialog("Error", format!("{error}"))),
    };
    if let Err(error) = std::fs::write(RESULT_FILE, &output) {
        let message = format!("{error}: '{RESULT_FILE}'");
        return Err(Failure::Dialog("Error", message));
    }
    Ok(output)
}

fn set_source(source: &mut Option<String>, value: &str) -> Result<(), Failure> {
    if source.is_some() {
        return Err(Failure::Usage(format!("unexpected argument {value}")));
    }
    *source = Some(value.to_string());
    Ok(())
}

/// Read a whole number as Python's int() does: an optional sign, digits and underscores
/// between them, and white space around.
fn parse_whole_number(text: &str) -> Option<i64> {
    let text = text.trim();
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    if digits.is_empty() || digits.starts_with('_') || digits.ends_with('_') || digits.contains("__") {
        return None;
    }
    let mut value: i64 = 0;
    for c in digits.chars() {
        if c == '_' {
            continue;
        }
        let digit = c.to_digit(10)? as i64;
        value = value.checked_mul(10)?.checked_add(digit)?;
    }
    Some(if negative { -value } else { value })
}

/// Add ".xml" to `name`, unless it has it or already names a file.
fn with_xml_suffix(name: &str) -> String {
    if name.ends_with(".xml") || Path::new(name).is_file() {
        name.to_string()
    } else {
        format!("{name}.xml")
    }
}
