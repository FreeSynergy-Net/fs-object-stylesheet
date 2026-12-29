//! `Stylesheet`: the checked list of rules.
//!
//! Pattern: Smart constructor with compiled ceilings – [`Stylesheet::new`] is the only way to make one: it counts rules, at-rules and
//! declarations (nested ones included) and the nesting depth against the [`Limits`]; a sheet that exists is within them.

use crate::{AtBody, Declaration, Limits, Rule, StylesheetProblem};

/// A stylesheet that passed its limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stylesheet {
    rules: Vec<Rule>,
}

#[derive(Default)]
struct Count {
    rules: usize,
    at_rules: usize,
    declarations: usize,
    bytes: usize,
}

fn declaration_bytes(declarations: &[Declaration]) -> usize {
    declarations
        .iter()
        .map(|d| d.property().as_str().len() + d.value().len())
        .sum()
}

fn walk(
    rules: &[Rule],
    depth: usize,
    limits: &Limits,
    count: &mut Count,
) -> Result<(), StylesheetProblem> {
    for rule in rules {
        count.rules += 1;
        if count.rules > limits.rules() {
            return Err(StylesheetProblem::TooManyRules);
        }
        match rule {
            Rule::Style {
                selector,
                declarations,
            } => {
                count.bytes += selector.as_str().len() + declaration_bytes(declarations);
                if declarations.len() > limits.declarations_per_rule() {
                    return Err(StylesheetProblem::TooManyDeclarations);
                }
                count.declarations += declarations.len();
            }
            Rule::At(at) => {
                count.at_rules += 1;
                if count.at_rules > limits.at_rules() {
                    return Err(StylesheetProblem::TooManyAtRules);
                }
                if depth + 1 > limits.depth() {
                    return Err(StylesheetProblem::TooDeep);
                }
                count.bytes += at.prelude().len();
                match at.body() {
                    AtBody::Declarations(declarations) => {
                        count.bytes += declaration_bytes(declarations);
                        if declarations.len() > limits.declarations_per_rule() {
                            return Err(StylesheetProblem::TooManyDeclarations);
                        }
                        count.declarations += declarations.len();
                    }
                    AtBody::Rules(inner) => walk(inner, depth + 1, limits, count)?,
                }
            }
        }
        if count.declarations > limits.declarations() {
            return Err(StylesheetProblem::TooManyDeclarations);
        }
        if count.bytes > limits.bytes() {
            return Err(StylesheetProblem::TooManyBytes);
        }
    }
    Ok(())
}

impl Stylesheet {
    /// A stylesheet from its rules, checked against `limits`.
    ///
    /// # Errors
    /// [`StylesheetProblem::TooManyRules`], [`StylesheetProblem::TooManyAtRules`], [`StylesheetProblem::TooManyDeclarations`],
    /// [`StylesheetProblem::TooDeep`], [`StylesheetProblem::TooManyBytes`] (the text bytes of every selector, prelude, property and value
    /// together, so a sheet built by words without a reader is bounded too).
    pub fn new(rules: Vec<Rule>, limits: &Limits) -> Result<Self, StylesheetProblem> {
        walk(&rules, 0, limits, &mut Count::default())?;
        Ok(Self { rules })
    }

    /// The rules in the order written.
    #[must_use]
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }
}
