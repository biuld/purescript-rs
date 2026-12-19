use super::*;

mod source_scope;

#[derive(serde::Deserialize)]
struct Case {
    name: String,
    source: String,
    support: Option<String>,
    accepted: bool,
    expected: Option<i32>,
    expected_codes: Vec<String>,
    quantified_application: bool,
}

fn cases() -> Vec<Case> {
    let cases: Vec<Case> = serde_json::from_str(include_str!("cases.json")).unwrap();
    assert_eq!(cases.len(), 32);
    assert_eq!(cases.iter().filter(|case| case.accepted).count(), 16);
    assert_eq!(
        cases
            .iter()
            .filter(|case| case.quantified_application)
            .count(),
        2
    );
    for case in &cases {
        assert_eq!(case.accepted, case.expected.is_some(), "{}", case.name);
        assert_eq!(
            !case.accepted,
            !case.expected_codes.is_empty(),
            "{}",
            case.name
        );
    }
    cases
}

fn accepted_sources() -> Vec<(String, String)> {
    let mut result = Vec::new();
    for (index, case) in cases()
        .into_iter()
        .enumerate()
        .filter(|(_, case)| case.accepted)
    {
        let module = format!("KindCase{index}");
        let source = case
            .source
            .replacen("module Main where", &format!("module {module} where"), 1)
            .replace("import Defs as D", &format!("import {module}.Support as D"));
        result.push((format!("{module}.purs"), source));
        if let Some(support) = case.support {
            result.push((
                format!("{module}/Support.purs"),
                support.replacen(
                    "module Defs where",
                    &format!("module {module}.Support where"),
                    1,
                ),
            ));
        }
    }
    result
}

#[test]
fn kind_normal_forms_compose_across_modules_and_entry_points() {
    let owned = accepted_sources();
    let sources = owned
        .iter()
        .map(|(name, source)| (name.as_str(), source.as_str()))
        .collect::<Vec<_>>();
    let (sources, _) = crate::prelude::prepend(&sources).unwrap();
    check_program(&sources).unwrap();
    check_program_types_lenient(&sources).unwrap();
}

fn reject(case: Case) {
    let mut sources = vec![("Main.purs", case.source.as_str())];
    if let Some(support) = &case.support {
        sources.push(("Defs.purs", support));
    }
    let (sources, prefix) = crate::prelude::prepend(&sources).unwrap();
    for errors in [
        check_program(&sources).unwrap_err(),
        check_program_types_lenient(&sources).unwrap_err(),
    ] {
        for code in &case.expected_codes {
            assert!(
                errors
                    .iter()
                    .any(|error| error.source == DiagnosticOrigin::Source(prefix)
                        && error.diagnostic.code == Some(code.as_str())),
                "{}: {errors:?}",
                case.name
            );
        }
    }
}

#[test]
fn kind_normal_forms_rejections_keep_native_codes_and_source_origins() {
    let rejected = cases()
        .into_iter()
        .filter(|case| !case.accepted && !case.quantified_application)
        .collect::<Vec<_>>();
    assert_eq!(rejected.len(), 14);
    for case in rejected {
        reject(case);
    }
}

#[test]
fn kind_normal_forms_same_sort_forwarding_preserves_alpha_equivalent_kinds() {
    // DEC-28: retain the native rejection, but do not require its name/scope
    // sensitivity. This acceptance alone does not prove per-use elaboration.
    let case = cases()
        .into_iter()
        .find(|case| case.name == "forall-sort-same")
        .unwrap();
    assert!(!case.accepted);
    assert_eq!(case.expected_codes, ["KindsDoNotUnify"]);
    let (sources, _) = crate::prelude::prepend(&[("Main.purs", case.source.as_str())]).unwrap();
    check_program(&sources).unwrap();
    check_program_types_lenient(&sources).unwrap();
}

#[test]
fn kind_normal_forms_quantified_different_sorts_do_not_unify() {
    reject(
        cases()
            .into_iter()
            .find(|case| case.name == "forall-sort-different")
            .unwrap(),
    );
}

#[test]
fn kind_normal_forms_values_execute_through_actual_wasm() {
    let mut owned = accepted_sources();
    owned.push(("Main.purs".into(), include_str!("Runtime.purs").into()));
    let sources = owned
        .iter()
        .map(|(name, source)| (name.as_str(), source.as_str()))
        .collect::<Vec<_>>();
    let Some(output) = run_program_with_prelude_wasmtime(&sources) else {
        return;
    };
    assert_eq!(
        output.status.code(),
        Some(42),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}
