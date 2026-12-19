use super::*;

#[derive(serde::Deserialize)]
struct Case {
    name: String,
    module: String,
    source: String,
    accepted: bool,
}

fn cohort(accepted: bool) -> Vec<(String, String)> {
    let cases: Vec<Case> = serde_json::from_str(include_str!("cases.json")).unwrap();
    cases
        .into_iter()
        .filter(|case| case.accepted == accepted)
        .map(|case| {
            assert!(
                case.source.starts_with("module Main where\n"),
                "{}",
                case.name
            );
            let source = case.source.replacen(
                "module Main where",
                &format!("module {} where", case.module),
                1,
            );
            (format!("{}.purs", case.module), source)
        })
        .collect()
}

#[test]
fn integer_literal_reference_acceptance_composes_across_modules_and_entry_points() {
    let owned = cohort(true);
    assert_eq!(owned.len(), 15);
    let sources = owned
        .iter()
        .map(|(name, source)| (name.as_str(), source.as_str()))
        .collect::<Vec<_>>();
    let (sources, _) = crate::prelude::prepend(&sources).unwrap();
    check_program(&sources).unwrap();
    check_program_types_lenient(&sources).unwrap();
}

#[test]
fn integer_literal_reference_rejections_keep_every_source_diagnostic() {
    let owned = cohort(false);
    assert_eq!(owned.len(), 17);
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
                .all(|error| error.diagnostic.code == Some("IntOutOfRange")),
            "{errors:?}"
        );
        for (index, (name, _)) in owned.iter().enumerate() {
            assert!(
                errors
                    .iter()
                    .any(|error| error.source == DiagnosticOrigin::Source(prefix + index)),
                "missing {}: {errors:?}",
                name
            );
        }
    }
}

#[test]
fn integer_literal_range_checks_include_private_unused_globals() {
    for header in ["module Main where", "module Main (main) where"] {
        let source = format!("{header}\nbad :: Int\nbad = 2147483648\nmain :: Int\nmain = 42\n");
        let sources = [("Main.purs", source.as_str())];
        for errors in [
            check_program(&sources).unwrap_err(),
            check_program_types_lenient(&sources).unwrap_err(),
        ] {
            assert!(
                errors.iter().any(|error| {
                    error.diagnostic.code == Some("IntOutOfRange")
                        && error.source == DiagnosticOrigin::Source(0)
                }),
                "{header}: {errors:?}"
            );
        }
    }
}

#[test]
fn integer_literal_values_cross_the_actual_runtime_boundary() {
    let mut owned = cohort(true);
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

#[test]
fn integer_literal_folding_retains_unused_primitive_binding_contracts() {
    let source = "module Main where\nimport Prelude\nforeign import \"psrs:intrinsic#intToNumber\" bad :: Int -> Int\nmain = negate 2147483648\n";
    let errors = compile_program_sources_with_prelude(&[("Main.purs", source)]).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|error| error.diagnostic.stage == "P8 primitive linking"),
        "{errors:?}"
    );
    assert!(
        !errors
            .iter()
            .any(|error| error.diagnostic.code == Some("IntOutOfRange")),
        "{errors:?}"
    );
}

#[test]
fn integer_literal_sign_candidates_require_the_actual_total_implementation() {
    let main = "module Main where\nimport Data.Ring (negate)\nmain = -2147483648\n";
    for implementation in [
        "x",
        "42",
        "intSub 1 x",
        "intAdd 0 x",
        "let ignored = intQuot 1 0 in intSub 0 x",
        "let ignored = (undefined :: Int) in intSub 0 x",
    ] {
        let source = format!(
            "module Data.Ring where\nimport Prim\nnegate :: Int -> Int\nnegate x = {implementation}\n"
        );
        let errors =
            check_program(&[("Data/Ring.purs", &source), ("Main.purs", main)]).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| error.diagnostic.code == Some("IntOutOfRange")),
            "{implementation}: {errors:?}"
        );
    }
}
