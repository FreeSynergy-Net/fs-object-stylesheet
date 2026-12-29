//! The parts and the sheet: what is accepted, what is refused with which closed cause, and that a ceiling can only be lowered.

use fs_object_stylesheet::{
    AtBody, AtKind, AtRule, DECLARATIONS_PER_RULE_CEILING, Declaration, Limits, Property, Rule,
    Selector, Stylesheet, StylesheetProblem,
};

fn declaration(property: &str, value: &str) -> Declaration {
    Declaration::new(
        Property::new(property, &Limits::default()).unwrap(),
        value,
        false,
        &Limits::default(),
    )
    .unwrap()
}

fn style(selector: &str, declarations: Vec<Declaration>) -> Rule {
    Rule::Style {
        selector: Selector::new(selector, &Limits::default()).unwrap(),
        declarations,
    }
}

fn media(inner: Vec<Rule>) -> Rule {
    Rule::At(
        AtRule::new(
            AtKind::Media,
            "(min-width: 600px)",
            AtBody::Rules(inner),
            &Limits::default(),
        )
        .unwrap(),
    )
}

#[test]
fn a_sheet_with_custom_properties_a_class_rule_and_a_media_rule_is_made() {
    let rules = vec![
        style(
            ":root",
            vec![
                declaration("--fs-radius", "4px"),
                declaration("--fs-scene-glow", "0.4"),
            ],
        ),
        style(
            ".fs-card-title",
            vec![declaration("color", "var(--fs-text)")],
        ),
        media(vec![style(
            ".fs-card-title",
            vec![declaration("font-size", "18px")],
        )]),
    ];
    let sheet = Stylesheet::new(rules, &Limits::default()).unwrap();
    assert_eq!(sheet.rules().len(), 3);
}

#[test]
fn the_selector_reads_root_and_one_class_and_nothing_else() {
    let limits = Limits::default();
    assert!(Selector::new(" :root ", &limits).unwrap().is_root());
    assert_eq!(
        Selector::new(".fs-card-title", &limits)
            .unwrap()
            .single_class(),
        Some("fs-card-title")
    );
    assert_eq!(
        Selector::new(".a .b", &limits).unwrap().single_class(),
        None
    );
    assert_eq!(
        Selector::new("div.a", &limits).unwrap().single_class(),
        None
    );
    assert_eq!(
        Selector::new(".a:hover", &limits).unwrap().single_class(),
        None
    );
}

#[test]
fn a_selector_or_a_value_with_a_forbidden_character_is_refused() {
    let limits = Limits::default();
    assert_eq!(
        Selector::new("", &limits),
        Err(StylesheetProblem::EmptySelector)
    );
    assert_eq!(
        Selector::new(".a { color: red }", &limits),
        Err(StylesheetProblem::SelectorCharacter)
    );
    assert_eq!(
        Selector::new(".a /* c */", &limits),
        Err(StylesheetProblem::SelectorCharacter)
    );
    let property = Property::new("color", &limits).unwrap();
    assert_eq!(
        Declaration::new(property.clone(), "red; background: blue", false, &limits),
        Err(StylesheetProblem::ValueCharacter)
    );
    assert_eq!(
        Declaration::new(property.clone(), "url(\"a", false, &limits),
        Err(StylesheetProblem::ValueUnbalanced)
    );
    assert_eq!(
        Declaration::new(property.clone(), "rgb(1, 2", false, &limits),
        Err(StylesheetProblem::ValueUnbalanced)
    );
    assert_eq!(
        Declaration::new(property, "", false, &limits),
        Err(StylesheetProblem::EmptyValue)
    );
}

#[test]
fn a_url_stays_text() {
    let limits = Limits::default();
    let property = Property::new("background", &limits).unwrap();
    let made =
        Declaration::new(property, "url(https://example.org/a.png)", false, &limits).unwrap();
    assert_eq!(made.value(), "url(https://example.org/a.png)");
}

#[test]
fn a_semicolon_inside_a_string_is_a_value_and_not_the_end() {
    let property = Property::new("content", &Limits::default()).unwrap();
    assert!(Declaration::new(property, "\"a;b\"", false, &Limits::default()).is_ok());
}

#[test]
fn property_names_are_checked() {
    assert!(
        Property::new("--fs-radius", &Limits::default())
            .unwrap()
            .is_custom()
    );
    assert!(
        !Property::new("color", &Limits::default())
            .unwrap()
            .is_custom()
    );
    for bad in ["", "--", "-", "1px", "a b", "a:b"] {
        assert_eq!(
            Property::new(bad, &Limits::default()),
            Err(StylesheetProblem::BadProperty),
            "{bad}"
        );
    }
}

#[test]
fn only_the_closed_set_of_at_rules_exists() {
    for name in ["media", "font-face", "keyframes", "property", "supports"] {
        assert_eq!(AtKind::from_name(name).unwrap().name(), name);
    }
    for name in ["import", "charset", "namespace", "layer", "page", ""] {
        assert_eq!(
            AtKind::from_name(name),
            Err(StylesheetProblem::AtRuleNotAllowed),
            "{name}"
        );
    }
}

#[test]
fn an_at_rule_needs_the_prelude_and_the_body_of_its_kind() {
    let limits = Limits::default();
    assert_eq!(
        AtRule::new(AtKind::Media, "", AtBody::Rules(vec![]), &limits).unwrap_err(),
        StylesheetProblem::AtRulePrelude
    );
    assert_eq!(
        AtRule::new(AtKind::FontFace, "x", AtBody::Declarations(vec![]), &limits).unwrap_err(),
        StylesheetProblem::AtRulePrelude
    );
    assert_eq!(
        AtRule::new(
            AtKind::Media,
            "screen",
            AtBody::Declarations(vec![]),
            &limits
        )
        .unwrap_err(),
        StylesheetProblem::AtRuleBody
    );
    assert!(
        AtRule::new(
            AtKind::FontFace,
            "",
            AtBody::Declarations(vec![declaration("font-family", "\"A\"")]),
            &limits
        )
        .is_ok()
    );
}

#[test]
fn a_third_nesting_of_at_rules_is_too_deep() {
    let two = media(vec![media(vec![style(
        ".a",
        vec![declaration("color", "red")],
    )])]);
    assert!(Stylesheet::new(vec![two.clone()], &Limits::default()).is_ok());
    let three = media(vec![two]);
    assert_eq!(
        Stylesheet::new(vec![three], &Limits::default()).unwrap_err(),
        StylesheetProblem::TooDeep
    );
}

#[test]
fn the_counts_are_bounded() {
    let many_rules: Vec<Rule> = (0..5).map(|_| style(".a", vec![])).collect();
    let few = Limits::builder().rules(4).build().unwrap();
    assert_eq!(
        Stylesheet::new(many_rules, &few).unwrap_err(),
        StylesheetProblem::TooManyRules
    );
    let wide: Vec<Declaration> = (0..=DECLARATIONS_PER_RULE_CEILING)
        .map(|_| declaration("color", "red"))
        .collect();
    assert_eq!(
        Stylesheet::new(vec![style(".a", wide)], &Limits::default()).unwrap_err(),
        StylesheetProblem::TooManyDeclarations
    );
    let one_at = Limits::builder().at_rules(1).build().unwrap();
    let two_at = vec![media(vec![]), media(vec![])];
    assert_eq!(
        Stylesheet::new(two_at, &one_at).unwrap_err(),
        StylesheetProblem::TooManyAtRules
    );
}

#[test]
fn a_limit_can_be_lowered_and_never_raised() {
    assert!(Limits::builder().bytes(1000).build().is_ok());
    assert_eq!(
        Limits::builder().bytes(usize::MAX).build().unwrap_err(),
        StylesheetProblem::LimitAboveCeiling
    );
    assert_eq!(
        Limits::builder().depth(3).build().unwrap_err(),
        StylesheetProblem::LimitAboveCeiling
    );
    assert_eq!(
        Limits::builder().bytes(0).build().unwrap_err(),
        StylesheetProblem::LimitAboveCeiling
    );
}

#[test]
fn the_refusal_word_is_the_variant_name() {
    assert_eq!(StylesheetProblem::TooDeep.word(), "TooDeep");
    assert_eq!(
        StylesheetProblem::AtRuleNotAllowed.to_string(),
        "AtRuleNotAllowed"
    );
}

#[test]
fn the_text_bytes_of_the_whole_sheet_are_bounded() {
    let small = Limits::builder().bytes(40).build().unwrap();
    let rule = || {
        style(
            ".fs-card-title",
            vec![
                declaration("color", "red"),
                declaration("background", "blue"),
            ],
        )
    };
    // one rule is 14 + 5 + 3 + 10 + 4 = 36 bytes: inside; two are 72: over
    assert!(Stylesheet::new(vec![rule()], &small).is_ok());
    assert_eq!(
        Stylesheet::new(vec![rule(), rule()], &small).unwrap_err(),
        StylesheetProblem::TooManyBytes
    );
}

#[test]
fn a_property_name_has_a_ceiling_a_caller_may_lower() {
    let short = Limits::builder().property(6).build().unwrap();
    assert!(Property::new("color", &short).is_ok());
    assert_eq!(
        Property::new("background", &short),
        Err(StylesheetProblem::BadProperty)
    );
    assert_eq!(
        Limits::builder().property(65).build().unwrap_err(),
        StylesheetProblem::LimitAboveCeiling
    );
}
