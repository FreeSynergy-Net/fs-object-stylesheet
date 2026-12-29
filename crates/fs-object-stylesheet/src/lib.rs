//! Pattern: Value type with smart constructors – the value of a stylesheet: rules, selectors, declarations and a closed set of at-rules.
//!
//! One value for the CSS reader (`fs-format-css`), the token operator (`fs-operator-theme`) and the module that stores themes. Every part is
//! made by a checked constructor; the ceilings ([`Limits`]) are compiled in and a caller may only lower them; a refusal names a closed
//! cause ([`StylesheetProblem`]). A `url(...)` in a value stays text and nothing here fetches, follows or reads anything.
//!
//! Not here: a parser (that is `fs-format-css`), a kind declaration (the module that stores stylesheets declares the kind in its sheet, with
//! fields and owned parts written only by its own words through [`Stylesheet::new`]), theme logic (that is `fs-operator-theme`).
//!
//! The crate depends on no other FreeSynergy crate.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod limits;
mod model;
mod problem;
mod stylesheet;
mod text;

pub use limits::{
    AT_RULES_CEILING, BYTES_CEILING, DECLARATIONS_CEILING, DECLARATIONS_PER_RULE_CEILING,
    DEPTH_CEILING, Limits, LimitsBuilder, PROPERTY_CEILING, RULES_CEILING, SELECTOR_CEILING,
    VALUE_CEILING,
};
pub use model::{AtBody, AtKind, AtRule, Declaration, Property, Rule, Selector};
pub use problem::StylesheetProblem;
pub use stylesheet::Stylesheet;
