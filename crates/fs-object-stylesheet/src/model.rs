//! The parts of a stylesheet: [`Property`], [`Selector`], [`Declaration`], [`AtKind`], [`AtRule`], [`Rule`].
//!
//! Pattern: Smart constructor – every part is made by a checked `new`; there is no public field and no other way to make one. A value is
//! kept as the text that was written (`url(...)` stays text, nothing is fetched); the selector is kept as text too, with two readers
//! ([`Selector::is_root`], [`Selector::single_class`]) so a consumer can tell `:root` and one class from everything else without parsing.

use crate::{Limits, StylesheetProblem, text};

/// A property name or a custom property name (`--fs-radius`), kept by name and never interpreted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Property(String);

impl Property {
    /// A property from its name.
    ///
    /// # Errors
    /// [`StylesheetProblem::BadProperty`].
    pub fn new(name: &str, limits: &Limits) -> Result<Self, StylesheetProblem> {
        text::property(name, limits.property())?;
        Ok(Self(name.to_owned()))
    }

    /// The name as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether this is a custom property (`--name`).
    #[must_use]
    pub fn is_custom(&self) -> bool {
        self.0.starts_with("--")
    }
}

/// A selector as written (trimmed), checked for its length and its characters, never parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selector(String);

impl Selector {
    /// A selector from its text.
    ///
    /// # Errors
    /// [`StylesheetProblem::EmptySelector`], [`StylesheetProblem::SelectorTooLong`], [`StylesheetProblem::SelectorCharacter`].
    pub fn new(selector: &str, limits: &Limits) -> Result<Self, StylesheetProblem> {
        let trimmed = selector.trim();
        text::selector(trimmed, limits.selector())?;
        Ok(Self(trimmed.to_owned()))
    }

    /// The selector as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether the selector is exactly `:root`.
    #[must_use]
    pub fn is_root(&self) -> bool {
        self.0 == ":root"
    }

    /// The class name (without the dot) when the selector is exactly one class `.name` of lower-case letters, digits and `-`.
    #[must_use]
    pub fn single_class(&self) -> Option<&str> {
        text::single_class(&self.0).then(|| &self.0[1..])
    }
}

/// One declaration: a property, its value as written and the `!important` mark.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    property: Property,
    value: String,
    important: bool,
}

impl Declaration {
    /// A declaration; the value is trimmed.
    ///
    /// # Errors
    /// [`StylesheetProblem::EmptyValue`], [`StylesheetProblem::ValueTooLong`], [`StylesheetProblem::ValueCharacter`],
    /// [`StylesheetProblem::ValueUnbalanced`].
    pub fn new(
        property: Property,
        value: &str,
        important: bool,
        limits: &Limits,
    ) -> Result<Self, StylesheetProblem> {
        let trimmed = value.trim();
        text::value(trimmed, limits.value())?;
        Ok(Self {
            property,
            value: trimmed.to_owned(),
            important,
        })
    }

    /// The property.
    #[must_use]
    pub fn property(&self) -> &Property {
        &self.property
    }

    /// The value as written.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Whether the declaration carries `!important`.
    #[must_use]
    pub fn important(&self) -> bool {
        self.important
    }
}

/// The closed set of at-rules; every other one is refused (`@import` included).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AtKind {
    /// `@media`: a prelude and nested rules.
    Media,
    /// `@font-face`: declarations, no prelude.
    FontFace,
    /// `@keyframes`: a name and nested rules whose selectors are the steps.
    Keyframes,
    /// `@property`: a custom property name and declarations.
    Property,
    /// `@supports`: a prelude and nested rules.
    Supports,
}

impl AtKind {
    /// The kind of an at-rule name (without the `@`, lower case).
    ///
    /// # Errors
    /// [`StylesheetProblem::AtRuleNotAllowed`] for every name outside the closed set.
    pub fn from_name(name: &str) -> Result<Self, StylesheetProblem> {
        match name {
            "media" => Ok(Self::Media),
            "font-face" => Ok(Self::FontFace),
            "keyframes" => Ok(Self::Keyframes),
            "property" => Ok(Self::Property),
            "supports" => Ok(Self::Supports),
            _ => Err(StylesheetProblem::AtRuleNotAllowed),
        }
    }

    /// The name without the `@`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Media => "media",
            Self::FontFace => "font-face",
            Self::Keyframes => "keyframes",
            Self::Property => "property",
            Self::Supports => "supports",
        }
    }

    fn holds_rules(self) -> bool {
        matches!(self, Self::Media | Self::Keyframes | Self::Supports)
    }
}

/// The body of an at-rule: declarations or nested rules, by its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AtBody {
    /// Declarations (`@font-face`, `@property`).
    Declarations(Vec<Declaration>),
    /// Nested rules (`@media`, `@keyframes`, `@supports`).
    Rules(Vec<Rule>),
}

/// An at-rule of the closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtRule {
    kind: AtKind,
    prelude: String,
    body: AtBody,
}

impl AtRule {
    /// An at-rule: the prelude is empty for `@font-face` and needed for the others; the body is declarations for `@font-face` and `@property`,
    /// rules for the rest.
    ///
    /// # Errors
    /// [`StylesheetProblem::AtRulePrelude`], [`StylesheetProblem::AtRuleBody`].
    pub fn new(
        kind: AtKind,
        prelude: &str,
        body: AtBody,
        limits: &Limits,
    ) -> Result<Self, StylesheetProblem> {
        let trimmed = prelude.trim();
        let prelude_ok = if kind == AtKind::FontFace {
            trimmed.is_empty()
        } else {
            text::selector(trimmed, limits.selector()).is_ok()
        };
        if !prelude_ok {
            return Err(StylesheetProblem::AtRulePrelude);
        }
        if matches!(body, AtBody::Rules(_)) != kind.holds_rules() {
            return Err(StylesheetProblem::AtRuleBody);
        }
        Ok(Self {
            kind,
            prelude: trimmed.to_owned(),
            body,
        })
    }

    /// The kind.
    #[must_use]
    pub fn kind(&self) -> AtKind {
        self.kind
    }

    /// The prelude as written (empty for `@font-face`).
    #[must_use]
    pub fn prelude(&self) -> &str {
        &self.prelude
    }

    /// The body.
    #[must_use]
    pub fn body(&self) -> &AtBody {
        &self.body
    }
}

/// One rule: a style rule (selector and declarations) or an at-rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rule {
    /// A selector and its declarations in the order written.
    Style {
        /// The selector.
        selector: Selector,
        /// The declarations.
        declarations: Vec<Declaration>,
    },
    /// An at-rule of the closed set.
    At(AtRule),
}
