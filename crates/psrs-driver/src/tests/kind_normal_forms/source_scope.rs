use super::*;

#[test]
fn alpha_renaming_unused_kind_binders_preserves_target_acceptance() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("alpha_cases.json")).unwrap();
    assert_eq!(cases.len(), 3);
    assert_eq!(
        cases.iter().map(|case| case.accepted).collect::<Vec<_>>(),
        [true, false, true]
    );
    for case in cases {
        let sources = [
            ("Main.purs", case.source.as_str()),
            ("Defs.purs", case.support.as_deref().unwrap()),
        ];
        let (sources, _) = crate::prelude::prepend(&sources).unwrap();
        check_program(&sources).unwrap();
        check_program_types_lenient(&sources).unwrap();
    }
}

#[test]
fn source_kind_scope_preserves_native_acceptance_and_diagnostic_origins() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("source_scope_cases.json")).unwrap();
    assert_eq!(cases.len(), 11);
    assert_eq!(cases.iter().filter(|case| case.accepted).count(), 4);
    for case in cases {
        if case.accepted {
            let (sources, _) =
                crate::prelude::prepend(&[("Main.purs", case.source.as_str())]).unwrap();
            check_program(&sources).unwrap();
            check_program_types_lenient(&sources).unwrap();
        } else {
            reject(case);
        }
    }
}

#[test]
fn a_polykind_identity_executes_with_its_dependent_binders() {
    let Some(output) = run_program_with_prelude_wasmtime(&[(
        "Main.purs",
        include_str!("SourceScopeRuntime.purs"),
    )]) else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

#[test]
fn source_forall_generalization_preserves_native_declaration_rules() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("scope_exports_cases.json")).unwrap();
    assert_eq!(cases.len(), 6);
    for case in cases {
        if case.accepted {
            let (sources, _) =
                crate::prelude::prepend(&[("Main.purs", case.source.as_str())]).unwrap();
            check_program(&sources).unwrap();
            check_program_types_lenient(&sources).unwrap();
        } else {
            reject(case);
        }
    }
}
