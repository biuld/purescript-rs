use super::*;

const A: &str = "module A where\nvalue :: Int\nvalue = 1\n";
const B: &str = "module B where\nvalue :: Int\nvalue = 2\n";
const MAIN: &str = "module Main where\nimport A (value)\nimport B\nmain :: Int\nmain = value\n";

fn assert_program_warning(warnings: &[ProgramWarning]) {
    let warnings: Vec<_> = warnings
        .iter()
        .filter(|warning| warning.diagnostic.code == Some("ScopeShadowing"))
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].source, DiagnosticOrigin::Source(2));
    assert_eq!(warnings[0].diagnostic.stage, "P3 resolve");
    let start = MAIN.find("import B").unwrap() as u32;
    assert_eq!(
        warnings[0].diagnostic.span,
        TextRange::new(start, start + "import B".len() as u32)
    );
}

#[test]
fn scope_warnings_survive_ordinary_lenient_and_diagnosis_paths() {
    let sources = [("A.purs", A), ("B.purs", B), ("Main.purs", MAIN)];
    let (_, warnings) = resolve_program_sources_with_warnings(&sources).unwrap();
    assert_program_warning(&warnings);
    assert_program_warning(&check_program_with_warnings(&sources).unwrap());
    assert_program_warning(&check_program_lenient_with_warnings(&sources).unwrap());
    assert_program_warning(&check_program_kinds_lenient_with_warnings(&sources).unwrap());
    assert_program_warning(&check_program_types_lenient_with_warnings(&sources).unwrap());
    let report = compile_program_sources_with_prelude_diagnosis(&sources, false);
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    assert!(report.frontend_trace.is_some());
    let artifact = report.artifact.expect("a selected name must compile");
    let warnings: Vec<_> = artifact
        .warnings
        .iter()
        .filter(|warning| warning.diagnostic.code == Some("ScopeShadowing"))
        .collect();
    assert_eq!(warnings.len(), 1);
    assert_eq!(
        warnings[0].source, 2,
        "trusted-prefix warnings must rebase to caller indices"
    );
    assert_eq!(warnings[0].diagnostic.stage, "P3 resolve");
    let Some(output) = run_program_with_wasmtime(&sources) else {
        return;
    };
    assert_eq!(
        output.status.code(),
        Some(1),
        "the explicitly imported value is 1, the open competitor is 2"
    );
}

#[test]
fn scope_warnings_are_per_use_and_not_emitted_at_definition() {
    for exports in ["", "(value)"] {
        for uses in [0, 1, 2, 3] {
            let source = format!(
                "module Main {exports} where\nimport A\nvalue :: Int\nvalue = 9\n{}",
                (0..uses)
                    .map(|index| format!("use{index} :: Int\nuse{index} = value\n"))
                    .collect::<String>()
            );
            let (_, warnings) = resolve_program_sources_with_warnings(&[
                ("A.purs", A),
                ("Main.purs", source.as_str()),
            ])
            .unwrap();
            let warnings: Vec<_> = warnings
                .iter()
                .filter(|warning| warning.diagnostic.code == Some("ScopeShadowing"))
                .collect();
            assert_eq!(warnings.len(), uses);
            let start = source.find("import A").unwrap() as u32;
            assert!(
                warnings
                    .iter()
                    .all(|warning| warning.source == DiagnosticOrigin::Source(1)
                        && warning.diagnostic.span == TextRange::new(start, start + 8))
            );
        }
    }
}

#[test]
fn partial_resolution_retains_warnings_when_a_later_name_fails() {
    let main = format!("{MAIN}\nbroken = missing\n");
    let modules = [("A.purs", A), ("B.purs", B), ("Main.purs", main.as_str())]
        .into_iter()
        .map(|(name, source)| lower_source_to_ast(name, source).unwrap())
        .collect();
    let output = psrs_resolve::resolve_program_partial_with_warnings(
        modules,
        psrs_resolve::ResolveOptions::default(),
    );
    assert!(output.modules[2].is_none());
    assert!(
        output
            .errors
            .iter()
            .any(|error| error.module == 2 && error.error.error_code() == Some("UnknownName"))
    );
    assert_eq!(output.warnings.len(), 1);
    assert_eq!(output.warnings[0].module, 2);
    assert_eq!(output.warnings[0].warning.error_code(), "ScopeShadowing");
}

#[test]
fn official_scope_shadowing_fixtures_report_p3_warning_at_the_user_import() {
    for (source, import) in [
        (
            include_str!("../../../../tests/upstream/warning/ScopeShadowing.purs"),
            "import Prelude",
        ),
        (
            include_str!("../../../../tests/upstream/warning/ScopeShadowing2.purs"),
            "import Data.Semigroup",
        ),
    ] {
        let warnings = check_source_with_warnings("Main.purs", source).unwrap();
        let start = source.find(import).unwrap() as u32;
        assert!(
            warnings.iter().any(|warning| warning.source == 0
                && warning.diagnostic.stage == "P3 resolve"
                && warning.diagnostic.code == Some("ScopeShadowing")
                && warning.diagnostic.span == TextRange::new(start, start + import.len() as u32)),
            "{warnings:?}"
        );
    }
}

#[test]
fn module_reexport_executes_the_local_winner_instead_of_the_open_import() {
    let local = "module Local (module A) where\nimport A\nvalue :: Int\nvalue = 2\n";
    let main = "module Main where\nimport Local (value)\nmain :: Int\nmain = value\n";
    let Some(output) =
        run_program_with_wasmtime(&[("A.purs", A), ("Local.purs", local), ("Main.purs", main)])
    else {
        return;
    };
    assert_eq!(
        output.status.code(),
        Some(2),
        "module A reexport must select the local value"
    );
}
