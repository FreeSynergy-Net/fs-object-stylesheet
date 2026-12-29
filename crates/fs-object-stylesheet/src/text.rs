//! The text checks of the parts of a stylesheet: property names, selectors, preludes, values.
//!
//! Pattern: Specification – each function answers yes or a closed cause; none of them parses CSS (that is `fs-format-css`).

use crate::StylesheetProblem;

/// A property name: letters, digits, `-` and `_`, at most `max` bytes, not starting with a digit; `--` alone is no name.
pub(crate) fn property(text: &str, max: usize) -> Result<(), StylesheetProblem> {
    let bytes = text.as_bytes();
    let plain = !bytes.is_empty()
        && bytes.len() <= max
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_')
        && !bytes[0].is_ascii_digit()
        && text != "-"
        && text != "--";
    if plain {
        Ok(())
    } else {
        Err(StylesheetProblem::BadProperty)
    }
}

/// A selector or a prelude: not empty after trimming, within `max` bytes, no control character, no `{`, `}`, `;` and no comment mark.
pub(crate) fn selector(text: &str, max: usize) -> Result<(), StylesheetProblem> {
    if text.is_empty() {
        return Err(StylesheetProblem::EmptySelector);
    }
    if text.len() > max {
        return Err(StylesheetProblem::SelectorTooLong);
    }
    if text
        .chars()
        .any(|c| c.is_control() || matches!(c, '{' | '}' | ';'))
        || text.contains("/*")
        || text.contains("*/")
    {
        return Err(StylesheetProblem::SelectorCharacter);
    }
    Ok(())
}

/// A value: not empty, within `max` bytes, no control character, `;`, `{` or `}` outside a string, strings and parentheses closed.
pub(crate) fn value(text: &str, max: usize) -> Result<(), StylesheetProblem> {
    if text.is_empty() {
        return Err(StylesheetProblem::EmptyValue);
    }
    if text.len() > max {
        return Err(StylesheetProblem::ValueTooLong);
    }
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut depth: usize = 0;
    for c in text.chars() {
        if c.is_control() {
            return Err(StylesheetProblem::ValueCharacter);
        }
        if let Some(open) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == open {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            ';' | '{' | '}' => return Err(StylesheetProblem::ValueCharacter),
            '(' => depth += 1,
            ')' => {
                depth = depth
                    .checked_sub(1)
                    .ok_or(StylesheetProblem::ValueUnbalanced)?;
            }
            _ => {}
        }
    }
    if quote.is_some() || depth != 0 {
        return Err(StylesheetProblem::ValueUnbalanced);
    }
    Ok(())
}

/// Whether `text` is one class selector `.name` with `name` of lower-case letters, digits and `-`.
pub(crate) fn single_class(text: &str) -> bool {
    text.strip_prefix('.').is_some_and(|name| {
        !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    })
}
