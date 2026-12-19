use super::*;

fn compare_case(name: &str, sources: &[(&str, &str)], expected: Option<&str>) {
    if purs_available() {
        let oracle = purs_sources_output(&format!("unreachable-instance-{name}"), sources);
        assert_eq!(
            oracle.status.success(),
            expected.is_none(),
            "{name}: {oracle:?}"
        );
        if let Some(code) = expected {
            assert!(
                purs_error_codes(&oracle).iter().any(|found| found == code),
                "{name}: {oracle:?}"
            );
        }
    }
    let ours = psrs_driver::check_program(sources);
    match expected {
        None => assert!(ours.is_ok(), "{name}: {:?}", ours.as_ref().err()),
        Some(code) => {
            let errors = ours.expect_err("the invalid instance or consumer must be rejected");
            assert_eq!(errors.len(), 1, "{name}: {errors:?}");
            assert_eq!(errors[0].diagnostic.code, Some(code), "{name}: {errors:?}");
            if name.ends_with("closed-use") {
                assert!(
                    errors[0].diagnostic.message.contains("Custom error"),
                    "{errors:?}"
                );
                assert!(
                    errors[0].diagnostic.message.contains("no Foo"),
                    "{errors:?}"
                );
            }
        }
    }
}

#[test]
fn empty_direct() {
    let sources = [(
        "Main.purs",
        "module Main where\nimport Prim.TypeError\n\nclass Foo t where\n  foo :: t -> Int\n  bar :: Int -> t\n\ninstance fooInt :: Fail (Text \"no Foo\") => Foo Int\n\nmain = 0\n",
    )];
    compare_case("empty-direct", &sources, None);
}

#[test]
fn partial_direct() {
    let sources = [(
        "Main.purs",
        "module Main where\nimport Prim.TypeError\n\nclass Foo t where\n  foo :: t -> Int\n  bar :: Int -> t\n\ninstance fooInt :: Fail (Text \"no Foo\") => Foo Int where\n  foo _ = 1\n\nmain = 0\n",
    )];
    compare_case("partial-direct", &sources, Some("MissingClassMember"));
}

#[test]
fn ordinary_namesake() {
    let sources = [(
        "Main.purs",
        "module Main where\n\nclass Fail t\nclass Foo t where\n  foo :: t -> Int\n  bar :: Int -> t\n\ninstance fooInt :: Fail Int => Foo Int\n\nmain = 0\n",
    )];
    compare_case("ordinary-namesake", &sources, Some("MissingClassMember"));
}

#[test]
fn qualified_facade() {
    let sources = [
        (
            "Errors.purs",
            "module Errors (module P) where\nimport Prim.TypeError as P\n",
        ),
        (
            "Main.purs",
            "module Main where\nimport Errors as E\n\nclass Foo t where\n  foo :: t -> Int\n  bar :: Int -> t\n\ninstance fooInt :: E.Fail (E.Text \"no Foo\") => Foo Int\n\nmain = 0\n",
        ),
    ];
    compare_case("qualified-facade", &sources, None);
}

#[test]
fn missing_superclass() {
    let sources = [(
        "Main.purs",
        "module Main where\nimport Prim.TypeError\n\nclass Super t where\n  super :: t -> Int\nclass Super t <= Foo t where\n  foo :: t -> Int\n\ninstance fooInt :: Fail (Text \"no Foo\") => Foo Int\n\nmain = 0\n",
    )];
    compare_case("missing-superclass", &sources, None);
}

#[test]
fn closed_use() {
    let sources = [(
        "Main.purs",
        "module Main where\nimport Prim.TypeError\n\nclass Foo t where\n  foo :: t -> Int\n  bar :: Int -> t\n\ninstance fooInt :: Fail (Text \"no Foo\") => Foo Int\n\nmain = foo 0\n",
    )];
    compare_case("closed-use", &sources, Some("NoInstanceFound"));
}

#[test]
fn no_fail() {
    let sources = [(
        "Main.purs",
        "module Main where\n\nclass Foo t where\n  foo :: t -> Int\n  bar :: Int -> t\n\ninstance fooInt :: Foo Int\n\nmain = 0\n",
    )];
    compare_case("no-fail", &sources, Some("MissingClassMember"));
}

#[test]
fn indirect_fail() {
    let sources = [(
        "Main.purs",
        "module Main where\nimport Prim.TypeError\n\nclass Fail (Text \"no Foo\") <= Impossible t\nclass Foo t where\n  foo :: t -> Int\n  bar :: Int -> t\n\ninstance fooInt :: Impossible Int => Foo Int\n\nmain = 0\n",
    )];
    compare_case("indirect-fail", &sources, Some("MissingClassMember"));
}

#[test]
fn malformed_doc() {
    let sources = [(
        "Main.purs",
        "module Main where\nimport Prim.TypeError\n\nclass Foo t where\n  foo :: t -> Int\n  bar :: Int -> t\n\ninstance fooInt :: Fail Int => Foo Int\n\nmain = 0\n",
    )];
    compare_case("malformed-doc", &sources, Some("KindsDoNotUnify"));
}

#[test]
fn polymorphic_head_and_runtime_context() {
    let source = include_str!("../fixtures/unreachable_dictionary.purs");
    compare_case(
        "polymorphic-runtime-context",
        &[("Main.purs", source)],
        None,
    );
}

#[test]
fn a_given_fail_can_select_the_instance_without_discarding_the_constraint() {
    let source = include_str!("../fixtures/unreachable_dictionary_given.purs");
    compare_case("given-fail", &[("Producer.purs", source)], None);
}

#[test]
fn imported_given_fail_still_reports_the_custom_error_at_a_closed_use() {
    let source = include_str!("../fixtures/unreachable_dictionary_given.purs");
    let facade = "module Facade (module P) where\nimport Producer as P\n";
    let main = "module Main where\nimport Facade as F\nmain = F.held\n";
    compare_case(
        "imported-closed-use",
        &[
            ("Producer.purs", source),
            ("Facade.purs", facade),
            ("Main.purs", main),
        ],
        Some("NoInstanceFound"),
    );
}

#[test]
fn another_report_only_primitive_cannot_authorize_missing_methods() {
    let source = "module Main where\nimport Prim (Int, class Partial)\nclass Foo a where\n  foo :: a -> Int\ninstance partialFoo :: Partial => Foo Int\nmain = 0\n";
    compare_case(
        "partial-is-not-fail",
        &[("Main.purs", source)],
        Some("MissingClassMember"),
    );
}

#[test]
fn warning_evidence_cannot_authorize_missing_methods() {
    let source = "module Main where\nimport Prim.TypeError\nclass Foo a where\n  foo :: a -> Int\ninstance warnedFoo :: Warn (Text \"a warning\") => Foo Int\nmain = 0\n";
    compare_case(
        "warn-is-not-fail",
        &[("Main.purs", source)],
        Some("MissingClassMember"),
    );
}

#[test]
fn head_variables_used_only_by_fail_evidence_remain_quantified() {
    let source = include_str!("../fixtures/unreachable_dictionary_phantom.purs");
    compare_case("phantom-fail-head", &[("Main.purs", source)], None);
}
