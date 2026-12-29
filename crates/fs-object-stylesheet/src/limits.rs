//! `Limits`: the bounds a stylesheet is checked against.
//!
//! Pattern: Specification with compiled ceilings – the defaults ARE the code ceilings; a caller (the module's sheet data, a settings profile,
//! a reader of foreign bytes) may only LOWER a bound, never raise it. The byte bound is for readers: a text is cut by it before anything is parsed.

use crate::StylesheetProblem;

/// The code ceiling of the bytes of a stylesheet text.
pub const BYTES_CEILING: usize = 256 * 1024;
/// The code ceiling of the rules (style rules and at-rules, nested ones included) of a sheet.
pub const RULES_CEILING: usize = 4096;
/// The code ceiling of the at-rules of a sheet.
pub const AT_RULES_CEILING: usize = 256;
/// The code ceiling of the declarations of a sheet.
pub const DECLARATIONS_CEILING: usize = 16_384;
/// The code ceiling of the declarations of one rule.
pub const DECLARATIONS_PER_RULE_CEILING: usize = 128;
/// The code ceiling of the bytes of a selector or a prelude.
pub const SELECTOR_CEILING: usize = 256;
/// The code ceiling of the bytes of a value.
pub const VALUE_CEILING: usize = 1024;
/// The code ceiling of the bytes of a property name.
pub const PROPERTY_CEILING: usize = 64;
/// The code ceiling of the nesting of at-rules (an `@media` in an `@media` is depth 2).
pub const DEPTH_CEILING: usize = 2;

/// The bounds of a stylesheet. The default is every code ceiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    bytes: usize,
    rules: usize,
    at_rules: usize,
    declarations: usize,
    declarations_per_rule: usize,
    selector: usize,
    value: usize,
    property: usize,
    depth: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            bytes: BYTES_CEILING,
            rules: RULES_CEILING,
            at_rules: AT_RULES_CEILING,
            declarations: DECLARATIONS_CEILING,
            declarations_per_rule: DECLARATIONS_PER_RULE_CEILING,
            selector: SELECTOR_CEILING,
            value: VALUE_CEILING,
            property: PROPERTY_CEILING,
            depth: DEPTH_CEILING,
        }
    }
}

fn lowered(wanted: Option<usize>, ceiling: usize) -> Result<usize, StylesheetProblem> {
    match wanted {
        None => Ok(ceiling),
        Some(0) => Err(StylesheetProblem::LimitAboveCeiling),
        Some(n) if n > ceiling => Err(StylesheetProblem::LimitAboveCeiling),
        Some(n) => Ok(n),
    }
}

impl Limits {
    /// A builder that starts at the code ceilings; each call may only lower one bound.
    #[must_use]
    pub fn builder() -> LimitsBuilder {
        LimitsBuilder::default()
    }

    /// The most bytes of a stylesheet text (readers cut by it before parsing).
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// The most rules (style rules and at-rules, nested ones included).
    #[must_use]
    pub fn rules(&self) -> usize {
        self.rules
    }

    /// The most at-rules.
    #[must_use]
    pub fn at_rules(&self) -> usize {
        self.at_rules
    }

    /// The most declarations in the whole sheet.
    #[must_use]
    pub fn declarations(&self) -> usize {
        self.declarations
    }

    /// The most declarations in one rule.
    #[must_use]
    pub fn declarations_per_rule(&self) -> usize {
        self.declarations_per_rule
    }

    /// The most bytes of a selector or an at-rule prelude.
    #[must_use]
    pub fn selector(&self) -> usize {
        self.selector
    }

    /// The most bytes of a value.
    #[must_use]
    pub fn value(&self) -> usize {
        self.value
    }

    /// The most bytes of a property name.
    #[must_use]
    pub fn property(&self) -> usize {
        self.property
    }

    /// The deepest nesting of at-rules.
    #[must_use]
    pub fn depth(&self) -> usize {
        self.depth
    }
}

/// The builder of [`Limits`]: every bound starts at its code ceiling and may only be lowered.
#[derive(Clone, Copy, Debug, Default)]
pub struct LimitsBuilder {
    bytes: Option<usize>,
    rules: Option<usize>,
    at_rules: Option<usize>,
    declarations: Option<usize>,
    declarations_per_rule: Option<usize>,
    selector: Option<usize>,
    value: Option<usize>,
    property: Option<usize>,
    depth: Option<usize>,
}

macro_rules! lower {
    ($($(#[$doc:meta])* $name:ident),+) => {
        $(
            $(#[$doc])*
            #[must_use]
            pub fn $name(mut self, wanted: usize) -> Self {
                self.$name = Some(wanted);
                self
            }
        )+
    };
}

impl LimitsBuilder {
    lower!(
        /// Lower the bytes of a text and of a whole sheet.
        bytes,
        /// Lower the rules.
        rules,
        /// Lower the at-rules.
        at_rules,
        /// Lower the declarations of a sheet.
        declarations,
        /// Lower the declarations of one rule.
        declarations_per_rule,
        /// Lower the bytes of a selector or prelude.
        selector,
        /// Lower the bytes of a value.
        value,
        /// Lower the bytes of a property name.
        property,
        /// Lower the nesting of at-rules.
        depth
    );

    /// The limits.
    ///
    /// # Errors
    /// [`StylesheetProblem::LimitAboveCeiling`] when a bound is zero or above its code ceiling.
    pub fn build(self) -> Result<Limits, StylesheetProblem> {
        Ok(Limits {
            bytes: lowered(self.bytes, BYTES_CEILING)?,
            rules: lowered(self.rules, RULES_CEILING)?,
            at_rules: lowered(self.at_rules, AT_RULES_CEILING)?,
            declarations: lowered(self.declarations, DECLARATIONS_CEILING)?,
            declarations_per_rule: lowered(
                self.declarations_per_rule,
                DECLARATIONS_PER_RULE_CEILING,
            )?,
            selector: lowered(self.selector, SELECTOR_CEILING)?,
            value: lowered(self.value, VALUE_CEILING)?,
            property: lowered(self.property, PROPERTY_CEILING)?,
            depth: lowered(self.depth, DEPTH_CEILING)?,
        })
    }
}
