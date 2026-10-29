use super::*;

#[test]
fn conflict_diagnostics_preserve_namespaces_and_separate_declarations() {
    if !purs_available() {
        return;
    }
    let a = "module A where\nvalue :: Int\nvalue = 1\nclass X a\n";
    let b = "module B where\nvalue :: Int\nvalue = 2\nclass X a\n";
    let c = "module C where\ndata X = C\n";
    let d = "module D where\ndata X = D\n";
    for (label, imports, declarations, occurrences, expected) in [
        (
            "one-use",
            "import A\nimport B",
            "f = value",
            vec!["value"],
            1,
        ),
        (
            "two-declarations",
            "import A\nimport B",
            "f = value\ng = value",
            vec!["value", "value"],
            2,
        ),
        (
            "one-expression",
            "import A\nimport B",
            "f = [value, value]",
            vec!["value"],
            1,
        ),
        (
            "qualified",
            "import A as Q\nimport B as Q",
            "f = Q.value\ng = Q.value",
            vec!["Q.value", "Q.value"],
            2,
        ),
        (
            "type-and-class",
            "import A\nimport B\nimport C\nimport D",
            "f :: X -> Int\nf _ = 0\ng :: forall a. X a => a -> a\ng x = x",
            vec!["X", "X"],
            2,
        ),
    ] {
        let main = format!("module Main where\n{imports}\n{declarations}\n");
        let sources = [
            ("A.purs", a),
            ("B.purs", b),
            ("C.purs", c),
            ("D.purs", d),
            ("Main.purs", main.as_str()),
        ];
        let oracle = purs_sources_output(&format!("conflict-diagnostics-{label}"), &sources);
        assert!(!oracle.status.success(), "{label}: {oracle:?}");
        assert_eq!(
            purs_error_codes(&oracle)
                .iter()
                .filter(|code| code.as_str() == "ScopeConflict")
                .count(),
            expected,
            "{label}: {oracle:?}"
        );
        let errors = psrs_driver::resolve_program_sources(&sources).unwrap_err();
        assert_eq!(errors.len(), expected, "{label}: {errors:?}");
        let declaration_start = main.find(declarations).unwrap();
        let mut search_start = declaration_start;
        for (error, occurrence) in errors.iter().zip(occurrences) {
            assert_eq!(error.source, psrs_driver::DiagnosticOrigin::Source(4));
            assert_eq!(error.diagnostic.code, Some("ScopeConflict"));
            assert_eq!(error.diagnostic.stage, "P3 resolve");
            let start = main[search_start..].find(occurrence).unwrap() + search_start;
            assert_eq!(error.diagnostic.span.start, start as u32, "{label}");
            // Native class constraints include the applied argument in their span;
            // the local diagnostic points at the selected class name itself.
            search_start = start + occurrence.len();
        }
    }
}
