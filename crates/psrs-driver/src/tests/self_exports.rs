use super::*;

const LOCAL: &str = include_str!("../../tests/fixtures/self_exports.purs");
const DEPENDENCY: &str =
    "module Dependency where\nimported :: Int -> Int -> Int\nimported x y = x\nnotLocal = 7\n";

#[test]
fn self_exports_preserve_the_complete_implicit_local_interface() {
    let consumer = "module Main where\nimport Local\nmain = value\n";
    let resolve = |local: &str| {
        resolve_program_sources(&[
            ("Dependency.purs", DEPENDENCY),
            ("Local.purs", local),
            ("Main.purs", consumer),
        ])
        .unwrap()
    };
    let implicit = resolve(LOCAL);
    for exports in ["module Local", "value, module Local, module Local"] {
        let local = LOCAL.replace(
            "module Local where",
            &format!("module Local ({exports}) where"),
        );
        let explicit = resolve(&local);
        let expected = &implicit[2].imports[0];
        let actual = &explicit[2].imports[0];
        let values = |import: &psrs_hir::Import| {
            let mut values: Vec<_> = import
                .symbols
                .iter()
                .map(|s| (s.external_name.clone(), s.symbol))
                .collect();
            values.sort_by(|a, b| a.0.cmp(&b.0));
            values
        };
        assert_eq!(values(actual), values(expected));
        let types = |import: &psrs_hir::Import| {
            let mut types: Vec<_> = import
                .types
                .iter()
                .map(|t| {
                    (
                        t.name.clone(),
                        t.reference,
                        t.constructors.clone(),
                        t.opaque,
                        t.namespace,
                    )
                })
                .collect();
            types.sort_by(|a, b| a.0.cmp(&b.0));
            types
        };
        assert_eq!(types(actual), types(expected));
        assert_eq!(actual.fixities.len(), 3);
        assert!(
            !actual
                .symbols
                .iter()
                .any(|s| s.external_name == "imported" || s.external_name == "notLocal")
        );
        let exports = explicit[1].exports.as_ref().unwrap();
        assert!(
            exports
                .types
                .iter()
                .any(|t| t.name == "Empty" && t.is_class)
        );
        assert!(exports.types.iter().any(|t| t.name == "Has" && t.is_class));
        assert!(
            exports
                .operators
                .iter()
                .any(|op| op.name == "<+>" && op.symbol.module == implicit[0].id)
        );
    }
}

#[test]
fn self_export_union_keeps_the_imported_entry_and_local_body_binding() {
    let a = "module A where\nvalue = 19\n";
    let main = "module Main where\nimport Local\nmain = intAdd value answer\n";
    for (exports, alias, expected) in [
        ("module D, module Local", "D", 42),
        ("module Local", "Local", 46),
    ] {
        let local = format!(
            "module Local ({exports}) where\nimport A as {alias}\nvalue = 23\nanswer = value\n"
        );
        let Some(output) = run_program_with_wasmtime(&[
            ("A.purs", a),
            ("Local.purs", local.as_str()),
            ("Main.purs", main),
        ]) else {
            return;
        };
        assert_eq!(output.status.code(), Some(expected), "{output:?}");
    }
}

#[test]
fn split_constructor_exports_execute_through_the_merged_interface() {
    let local = "module Local (Token(First), module Local, Token(Second)) where\ndata Token = First Int | Second Int\n";
    let main = "module Main where\nimport Local\nselect :: Token -> Int\nselect (First n) = n\nselect (Second n) = n\nmain = intAdd (select (First 19)) (select (Second 23))\n";
    let Some(output) = run_program_with_wasmtime(&[("Local.purs", local), ("Main.purs", main)])
    else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}

#[test]
fn self_exports_compose_with_imported_module_exports_and_execute() {
    let local = "module Local (module Local, module D) where\nimport Dependency as D\nvalue = 23\n";
    let main = "module Main where\nimport Local\nmain = intAdd value (imported 19 0)\n";
    let Some(output) = run_program_with_wasmtime(&[
        ("Dependency.purs", DEPENDENCY),
        ("Local.purs", local),
        ("Main.purs", main),
    ]) else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}
