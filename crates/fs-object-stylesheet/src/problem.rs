//! `StylesheetProblem`: why a part of a stylesheet is refused.
//!
//! Pattern: Value object – a plain code, compared by value; the code word is the name of the variant. A refusal names only a closed cause,
//! never a parser message and never the text that was refused.

/// Why a part of a stylesheet is refused; the first rule it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StylesheetProblem {
    /// A limit asked for is zero or above its code ceiling.
    LimitAboveCeiling,
    /// More rules than the limit.
    TooManyRules,
    /// More text bytes (selectors, preludes, properties and values together) than the limit.
    TooManyBytes,
    /// More at-rules than the limit.
    TooManyAtRules,
    /// More declarations than the limit (in one rule or in the whole sheet).
    TooManyDeclarations,
    /// At-rules nested deeper than the limit.
    TooDeep,
    /// A selector with nothing in it.
    EmptySelector,
    /// A selector longer than the limit.
    SelectorTooLong,
    /// A selector with a character that can never stand in one (a control character, `{`, `}`, `;`, a comment mark).
    SelectorCharacter,
    /// A property that is no property name or custom property name.
    BadProperty,
    /// A declaration with no value.
    EmptyValue,
    /// A value longer than the limit.
    ValueTooLong,
    /// A value with a control character, or `;`, `{`, `}` outside a string.
    ValueCharacter,
    /// A value with an open string or an open or extra parenthesis.
    ValueUnbalanced,
    /// An at-rule name that is not in the closed set.
    AtRuleNotAllowed,
    /// The prelude of an at-rule is empty where it is needed, given where it is not, too long, or has a character that can never stand in one.
    AtRulePrelude,
    /// The body of an at-rule is of the wrong shape for its kind (declarations where rules belong, or the other way round).
    AtRuleBody,
}

impl StylesheetProblem {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::LimitAboveCeiling => "LimitAboveCeiling",
            Self::TooManyRules => "TooManyRules",
            Self::TooManyBytes => "TooManyBytes",
            Self::TooManyAtRules => "TooManyAtRules",
            Self::TooManyDeclarations => "TooManyDeclarations",
            Self::TooDeep => "TooDeep",
            Self::EmptySelector => "EmptySelector",
            Self::SelectorTooLong => "SelectorTooLong",
            Self::SelectorCharacter => "SelectorCharacter",
            Self::BadProperty => "BadProperty",
            Self::EmptyValue => "EmptyValue",
            Self::ValueTooLong => "ValueTooLong",
            Self::ValueCharacter => "ValueCharacter",
            Self::ValueUnbalanced => "ValueUnbalanced",
            Self::AtRuleNotAllowed => "AtRuleNotAllowed",
            Self::AtRulePrelude => "AtRulePrelude",
            Self::AtRuleBody => "AtRuleBody",
        }
    }
}

impl std::fmt::Display for StylesheetProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for StylesheetProblem {}
