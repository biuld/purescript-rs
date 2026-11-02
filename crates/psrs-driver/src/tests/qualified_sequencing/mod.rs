use super::*;

#[derive(serde::Deserialize)]
struct Case {
    name: String,
    source: String,
    support: Option<String>,
    accepted: bool,
    expected: Option<i32>,
    expected_code: Option<String>,
}

fn cases() -> Vec<Case> {
    let cases: Vec<Case> = serde_json::from_str(include_str!("cases.json")).unwrap();
    for case in &cases {
        assert_eq!(case.accepted, case.expected.is_some(), "{}", case.name);
        assert_eq!(
            !case.accepted,
            case.expected_code.is_some(),
            "{}",
            case.name
        );
    }
    cases
}

fn accepted_sources() -> Vec<(String, String)> {
    let mut result = Vec::new();
    let mut covered = 0;
    for (index, case) in cases().into_iter().enumerate() {
        if !case.accepted || case.name.contains("wildcard-capture") {
            continue;
        }
        covered += 1;
        let module = format!("SequencingCase{index}");
        let source = case
            .source
            .replacen("module Main where", &format!("module {module} where"), 1)
            .replace("import Ops as Q", &format!("import {module}.Support as Q"));
        result.push((format!("{module}.purs"), source));
        if let Some(support) = case.support {
            result.push((
                format!("{module}/Support.purs"),
                support.replacen(
                    "module Ops where",
                    &format!("module {module}.Support where"),
                    1,
                ),
            ));
        }
    }
    assert_eq!(covered, 17);
    result
}

#[test]
fn qualified_sequencing_acceptance_composes_across_modules_and_entry_points() {
    let owned = accepted_sources();
    let sources = owned
        .iter()
        .map(|(name, source)| (name.as_str(), source.as_str()))
        .collect::<Vec<_>>();
    let (sources, _) = crate::prelude::prepend(&sources).unwrap();
    check_program(&sources).unwrap();
    check_program_types_lenient(&sources).unwrap();
}

#[test]
fn qualified_sequencing_rejections_keep_the_native_codes_and_source_origins() {
    for case in cases().into_iter().filter(|case| !case.accepted) {
        let mut owned = vec![("Main.purs".to_owned(), case.source)];
        if let Some(support) = case.support {
            owned.push(("Ops.purs".to_owned(), support));
        }
        let sources = owned
            .iter()
            .map(|(name, source)| (name.as_str(), source.as_str()))
            .collect::<Vec<_>>();
        let (sources, prefix) = crate::prelude::prepend(&sources).unwrap();
        for errors in [
            check_program(&sources).unwrap_err(),
            check_program_types_lenient(&sources).unwrap_err(),
        ] {
            assert!(
                errors
                    .iter()
                    .any(|error| error.source == DiagnosticOrigin::Source(prefix)
                        && error.diagnostic.code == case.expected_code.as_deref()),
                "{}: {errors:?}",
                case.name
            );
        }
    }
}

fn expect_value(sources: &[(&str, &str)], expected: i32) {
    let Some(output) = run_program_with_prelude_wasmtime(sources) else {
        return;
    };
    assert_eq!(
        output.status.code(),
        Some(expected),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

#[test]
fn qualified_sequencing_values_execute_through_the_actual_runtime() {
    let mut owned = accepted_sources();
    owned.push(("Main.purs".into(), include_str!("Runtime.purs").into()));
    let sources = owned
        .iter()
        .map(|(name, source)| (name.as_str(), source.as_str()))
        .collect::<Vec<_>>();
    expect_value(&sources, 42);
}

#[test]
fn qualified_sequencing_discard_parameters_cannot_capture_legal_source_names() {
    // These keep their exact source bytes: changing the module header would
    // move the old span-derived name and hide the original capture defect.
    let captures = cases()
        .into_iter()
        .filter(|case| case.name.contains("wildcard-capture"))
        .collect::<Vec<_>>();
    assert_eq!(captures.len(), 2);
    for case in captures {
        expect_value(&[("Main.purs", &case.source)], case.expected.unwrap());
    }
}

#[test]
fn qualified_sequencing_indexed_classes_execute_both_operation_families() {
    expect_value(
        &[
            (
                "IxMonad.purs",
                include_str!("../../../../../tests/upstream/passing/QualifiedDo/IxMonad.purs"),
            ),
            (
                "IxApplicative.purs",
                include_str!(
                    "../../../../../tests/upstream/passing/QualifiedAdo/IxApplicative.purs"
                ),
            ),
            ("Main.purs", include_str!("Indexed.purs")),
        ],
        42,
    );
}

#[test]
fn qualified_sequencing_rejects_incompatible_index_transitions_before_erasure() {
    for operation in ["M", "A"] {
        let original = format!("{operation}.pure 22 :: Indexed Boolean String Int");
        let wrong = format!("{operation}.pure 22 :: Indexed Int String Int");
        let source = include_str!("Indexed.purs").replace(&original, &wrong);
        assert_ne!(source, include_str!("Indexed.purs"));
        let sources = [
            (
                "IxMonad.purs",
                include_str!("../../../../../tests/upstream/passing/QualifiedDo/IxMonad.purs"),
            ),
            (
                "IxApplicative.purs",
                include_str!(
                    "../../../../../tests/upstream/passing/QualifiedAdo/IxApplicative.purs"
                ),
            ),
            ("Main.purs", source.as_str()),
        ];
        let (sources, prefix) = crate::prelude::prepend(&sources).unwrap();
        for errors in [
            check_program(&sources).unwrap_err(),
            check_program_types_lenient(&sources).unwrap_err(),
        ] {
            assert!(
                errors
                    .iter()
                    .any(|error| error.source == DiagnosticOrigin::Source(prefix + 2)
                        && error.diagnostic.code == Some("TypesDoNotUnify")),
                "{operation}: {errors:?}"
            );
        }
    }
}
