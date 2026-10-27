use super::*;

#[test]
fn module_self_exports_match_official_purs() {
    if !purs_available() {
        eprintln!("skipping: purs is not installed");
        return;
    }
    let fixture = include_str!("../fixtures/self_exports.purs");
    let dependency = "module Dependency where\nimported :: Int -> Int -> Int\nimported x y = x\n";
    for (name, exports, consumer, accepted) in [
        ("complete", "module Local", "main = value", true),
        (
            "repeat",
            "value, module Local, module Local",
            "main = value",
            true,
        ),
        ("imported-alias", "module Local", "main = 42 <+> 0", true),
        (
            "no-import-leak",
            "module Local",
            "main = imported 42 0",
            false,
        ),
        ("unknown-module", "module Missing", "main = 42", false),
    ] {
        let local = fixture.replace(
            "module Local where",
            &format!("module Local ({exports}) where"),
        );
        let main = format!("module Main where\nimport Local\n{consumer}\n");
        let sources = [
            ("Dependency.purs", dependency),
            ("Local.purs", local.as_str()),
            ("Main.purs", main.as_str()),
        ];
        let oracle = purs_sources_with_foreign_output(
            &format!("self-export-{name}"),
            &sources,
            &[("Local.js", "export const foreignValue = 42;\n")],
        );
        assert_eq!(oracle.status.success(), accepted, "{name}: {oracle:?}");
        let ours = psrs_driver::resolve_program_sources(&sources);
        assert_eq!(ours.is_ok(), accepted, "{name}: {ours:?}");
    }
}

#[test]
fn self_export_union_preserves_explicit_filters_and_export_order() {
    if !purs_available() {
        eprintln!("skipping: purs is not installed");
        return;
    }
    let a = "module A where\nvalue :: Int\nvalue = 19\ndata Token = Token\n";
    for (name, exports, body, consumer, code) in [
        (
            "self-first",
            "module Local, module D",
            "import A as D\nvalue = 23",
            "main = value",
            Some("ExportConflict"),
        ),
        (
            "import-first",
            "module D, module Local",
            "import A as D\nvalue = 23",
            "main = value",
            None,
        ),
        (
            "partial-type-first",
            "Token(), module Local",
            "data Token = Token",
            "main = Token",
            Some("UnknownName"),
        ),
        (
            "self-named-qualifier",
            "module Local",
            "import A as Local\nvalue = 23",
            "main = value",
            None,
        ),
        (
            "partial-type-last",
            "module Local, Token()",
            "data Token = Token",
            "main = Token",
            Some("UnknownName"),
        ),
        (
            "imported-type",
            "module D, module Local",
            "import A as D\ndata Token = LocalToken",
            "main = Token",
            None,
        ),
        (
            "combined-type-filters",
            "Token(), module Local, Token(..)",
            "data Token = Token",
            "main = Token",
            None,
        ),
        (
            "combined-type-filters-reversed",
            "Token(..), module Local, Token()",
            "data Token = Token",
            "main = Token",
            None,
        ),
        (
            "local-class",
            "module D, module Local",
            "import A as D\nclass Token a",
            "main = 1",
            Some("ExportConflict"),
        ),
        (
            "split-constructors",
            "Token(First), Token(Second)",
            "data Token = First | Second",
            "main = First",
            None,
        ),
        (
            "split-constructors-self",
            "Token(First), module Local, Token(Second)",
            "data Token = First | Second",
            "main = First",
            None,
        ),
        (
            "incomplete-constructors-self",
            "Token(First), module Local",
            "data Token = First | Second",
            "main = 1",
            Some("TransitiveDctorExportError"),
        ),
        (
            "imported-class",
            "module D, module Local",
            "import Classes as D\ndata Other = Other",
            "main :: forall a. Token a => a -> a\nmain x = x",
            None,
        ),
        (
            "reexported-class",
            "module D, module Local",
            "import Facade as D\ndata Other = Other",
            "main :: forall a. Token a => a -> a\nmain x = x",
            None,
        ),
    ] {
        let local = format!("module Local ({exports}) where\n{body}\n");
        let main = format!("module Main where\nimport Local\n{consumer}\n");
        let sources = [
            ("A.purs", a),
            ("Classes.purs", "module Classes where\nclass Token a\n"),
            (
                "Facade.purs",
                "module Facade (module Classes) where\nimport Classes\n",
            ),
            ("Local.purs", local.as_str()),
            ("Main.purs", main.as_str()),
        ];
        let oracle = purs_sources_output(&format!("self-union-{name}"), &sources);
        assert_eq!(
            oracle.status.success(),
            code.is_none(),
            "{name}: {oracle:?}"
        );
        let ours = psrs_driver::resolve_program_sources(&sources);
        assert_eq!(ours.is_ok(), code.is_none(), "{name}: {ours:?}");
        if let Some(code) = code {
            assert!(
                purs_error_codes(&oracle)
                    .iter()
                    .any(|actual| actual == code),
                "{name}: {oracle:?}"
            );
            assert!(
                ours.unwrap_err()
                    .iter()
                    .any(|e| e.diagnostic.code == Some(code)),
                "{name}"
            );
        }
    }
}
