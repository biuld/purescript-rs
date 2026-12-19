use super::*;

#[derive(serde::Deserialize)]
struct Case {
    name: String,
    source: String,
    accepted: bool,
    expected_codes: Vec<String>,
}

fn cases() -> Vec<Case> {
    serde_json::from_str(include_str!("cases.json")).unwrap()
}

#[test]
fn given_scope_respects_caller_unknowns_forall_binders_and_given_equality() {
    let cases = cases();
    assert_eq!(cases.len(), 4);
    assert_eq!(cases.iter().filter(|case| case.accepted).count(), 2);
    for case in cases {
        let sources = [("Main.purs", case.source.as_str())];
        let result = check_program(&sources);
        if case.accepted {
            result.unwrap_or_else(|errors| panic!("{}: {errors:?}", case.name));
            check_program_types_lenient(&sources).unwrap();
        } else {
            let errors = result.unwrap_err();
            for code in case.expected_codes {
                assert!(
                    errors.iter().any(|error| {
                        error.diagnostic.code == Some(code.as_str())
                            && matches!(error.source, DiagnosticOrigin::Source(0))
                    }),
                    "{}: {errors:?}",
                    case.name
                );
            }
        }
    }
}

#[test]
fn qualified_constructor_fields_execute_at_type_and_symbol_indices() {
    for case in cases().into_iter().filter(|case| case.accepted) {
        let Some(output) = run_program_with_wasmtime(&[("Main.purs", &case.source)]) else {
            return;
        };
        assert_eq!(output.status.code(), Some(42), "{}: {output:?}", case.name);
        assert!(output.stdout.is_empty(), "{}: {output:?}", case.name);
        assert!(output.stderr.is_empty(), "{}: {output:?}", case.name);
    }
}

#[test]
fn official_polykind_binding_group_compiles_and_executes() {
    let source = include_str!("../../../../../tests/upstream/passing/PolykindBindingGroup2.purs");
    let Some(output) = run_program_with_prelude_wasmtime(&[("Main.purs", source)]) else {
        return;
    };
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(output.stdout, b"Done\n");
    assert!(output.stderr.is_empty(), "{output:?}");
}
