use super::*;

#[test]
fn alias_export_conflicts_use_declaration_origins_instead_of_target_ids() {
    if !purs_available() {
        return;
    }
    for (category, export, import, declaration) in [
        ("value", "(+++)", "value", "value"),
        ("type", "type (+++)", "T", "type T"),
    ] {
        let base = "module Base where\nvalue x = x\ntype T a = a\n";
        let left = format!(
            "module Left ({export}) where\nimport Base ({import})\ninfixr 3 {declaration} as +++\n"
        );
        let right = format!(
            "module Right ({export}) where\nimport Base ({import})\ninfixl 7 {declaration} as +++\n"
        );
        let facade = "module Facade (module Left) where\nimport Left\n";
        for (other, accepted) in [("Facade", true), ("Right", false)] {
            let main = format!(
                "module Main (module L, module R) where\nimport Left as L\nimport {other} as R\n"
            );
            let sources = [
                ("Base.purs", base),
                ("Left.purs", left.as_str()),
                ("Right.purs", right.as_str()),
                ("Facade.purs", facade),
                ("Main.purs", main.as_str()),
            ];
            let oracle =
                purs_sources_output(&format!("alias-origin-{category}-{accepted}"), &sources);
            assert_eq!(oracle.status.success(), accepted, "{oracle:?}");
            let ours = psrs_driver::resolve_program_sources(&sources);
            assert_eq!(ours.is_ok(), accepted, "{:?}", ours.as_ref().err());
            if accepted {
                let ours = ours.unwrap();
                let left = &ours[4].imports[0].fixities[0];
                let facade = &ours[4].imports[1].fixities[0];
                assert_eq!(left.target, facade.target);
                assert_eq!(
                    left.defined_in,
                    psrs_hir::DefinitionOrigin::Source(psrs_hir::ModuleId(1))
                );
                assert_eq!(left, facade);
            } else {
                assert!(
                    purs_error_codes(&oracle)
                        .iter()
                        .any(|code| code == "ExportConflict")
                );
                assert!(
                    ours.unwrap_err()
                        .iter()
                        .any(|error| error.diagnostic.code == Some("ExportConflict"))
                );
            }
        }
    }
}

#[test]
fn operator_imports_and_reexports_preserve_the_selected_namespace() {
    let library = "module A (value, Pair, (+++), type (+++)) where\nvalue x y = x\ninfixr 4 value as +++\ntype Pair a b = a\ninfixl 5 type Pair as +++\n";
    for (selection, namespace, precedence) in [
        ("(+++)", psrs_hir::FixityNamespace::Value, 4),
        ("type (+++)", psrs_hir::FixityNamespace::Type, 5),
    ] {
        let facade = format!("module Facade (module A) where\nimport A ({selection})\n");
        let sources = [("A.purs", library), ("Facade.purs", facade.as_str())];
        if purs_available() {
            let oracle = purs_sources_output(&format!("operator-import-{precedence}"), &sources);
            assert!(oracle.status.success(), "{oracle:?}");
        }
        let ours = psrs_driver::resolve_program_sources(&sources)
            .expect("the selected operator namespace must survive module reexport");
        let import = &ours[1].imports[0];
        assert_eq!(import.fixities.len(), 1);
        assert_eq!(import.fixities[0].namespace, namespace);
        assert_eq!(import.fixities[0].precedence, precedence);
        for (body, accepted) in [
            (
                "f = (+++) 42 99",
                namespace == psrs_hir::FixityNamespace::Value,
            ),
            (
                "f :: Int +++ Int\nf = 42",
                namespace == psrs_hir::FixityNamespace::Type,
            ),
        ] {
            let main = format!("module Main where\nimport Facade\n{body}\n");
            let consumers = [
                ("A.purs", library),
                ("Facade.purs", facade.as_str()),
                ("Main.purs", main.as_str()),
            ];
            if purs_available() {
                let oracle = purs_sources_output(
                    &format!("operator-import-consumer-{precedence}-{accepted}"),
                    &consumers,
                );
                assert_eq!(oracle.status.success(), accepted, "{oracle:?}");
                if !accepted {
                    assert!(
                        purs_error_codes(&oracle)
                            .iter()
                            .any(|code| code == "UnknownName")
                    );
                }
            }
            let checked = psrs_driver::check_program(&consumers);
            assert_eq!(checked.is_ok(), accepted, "{:?}", checked.as_ref().err());
        }
        let exports = ours[1].exports.as_ref().unwrap();
        match namespace {
            psrs_hir::FixityNamespace::Value => {
                assert!(import.types.is_empty());
                assert_eq!(exports.operators.len(), 1);
                assert!(exports.type_operators.is_empty());
            }
            psrs_hir::FixityNamespace::Type => {
                assert!(import.symbols.is_empty());
                assert_eq!(import.types[0].namespace, psrs_hir::Namespace::TypeOperator);
                assert!(exports.operators.is_empty());
                assert_eq!(exports.type_operators.len(), 1);
                assert!(exports.types.is_empty());
            }
        }
    }
}

#[test]
fn hiding_uses_the_exposed_constructor_selection_and_namespace() {
    if !purs_available() {
        return;
    }
    let a = "module A where\ndata T = First | Second\nclass C a\n";
    for (hiding, visible) in [
        ("T", true),
        ("T(First)", true),
        ("T(..)", false),
        ("class C", true),
    ] {
        for (label, body) in [
            ("type", "f :: T -> T\nf x = x"),
            ("first", "f = First"),
            ("second", "f = Second"),
        ] {
            let main = format!("module Main where\nimport A hiding ({hiding})\n{body}\n");
            let sources = [("A.purs", a), ("Main.purs", main.as_str())];
            let oracle =
                purs_sources_output(&format!("namespace-hiding-{hiding}-{label}"), &sources);
            assert_eq!(
                oracle.status.success(),
                visible,
                "{hiding} {label}: {oracle:?}"
            );
            let ours = psrs_driver::resolve_program_sources(&sources);
            assert_eq!(
                ours.is_ok(),
                visible,
                "{hiding} {label}: {:?}",
                ours.as_ref().err()
            );
            if !visible {
                assert!(
                    purs_error_codes(&oracle)
                        .iter()
                        .any(|code| code == "UnknownName")
                );
                assert!(
                    ours.unwrap_err()
                        .iter()
                        .any(|error| error.diagnostic.code == Some("UnknownName"))
                );
            }
        }
    }
}

#[test]
fn producer_exports_retain_both_class_and_data_namespaces() {
    if !purs_available() {
        return;
    }
    // Compare producing interfaces directly. The native reverse-category
    // consumer/externs re-elaboration inconsistency is recorded separately in
    // the acceptance record, rather than treated as a declaration rule.
    for (name, dependency, local) in [
        ("imported-class", "class Token a", "data Token = Item"),
        ("local-class", "data Token = Item", "class Token a"),
    ] {
        let dependency = format!("module Dependency where\n{dependency}\n");
        let local = format!(
            "module Local (module D, module Local) where\nimport Dependency as D\n{local}\n"
        );
        let sources = [
            ("Dependency.purs", dependency.as_str()),
            ("Local.purs", local.as_str()),
        ];
        let oracle = purs_sources_output(&format!("namespace-producer-{name}"), &sources);
        assert!(oracle.status.success(), "{name}: {oracle:?}");
        let ours = psrs_driver::resolve_program_sources(&sources)
            .expect("separate namespaces must survive");
        let entries: Vec<_> = ours[1]
            .exports
            .as_ref()
            .unwrap()
            .types
            .iter()
            .filter(|ty| ty.name == "Token")
            .collect();
        assert_eq!(entries.len(), 2);
        assert!(entries.iter().any(|ty| ty.is_class));
        assert!(entries.iter().any(|ty| !ty.is_class));
        assert_ne!(entries[0].reference, entries[1].reference);
    }
}

#[test]
fn primitive_type_and_class_entries_remain_separate() {
    if !purs_available() {
        return;
    }
    for (module, member) in [
        ("Prim", "Partial"),
        ("Prim.Coerce", "Coercible"),
        ("Prim.Row", "Union"),
    ] {
        for class in [false, true] {
            let marker = if class { "class " } else { "" };
            let source =
                format!("module Main where\nimport {module} ({marker}{member})\nvalue = 1\n");
            let sources = [("Main.purs", source.as_str())];
            let oracle =
                purs_sources_output(&format!("primitive-namespace-{module}-{class}"), &sources);
            assert!(oracle.status.success(), "{oracle:?}");
            let ours = psrs_driver::resolve_program_sources(&sources).unwrap();
            assert_eq!(
                ours[0].imports[0].types[0].namespace,
                if class {
                    psrs_hir::Namespace::Class
                } else {
                    psrs_hir::Namespace::Type
                }
            );
        }
    }
    for (import, accepted) in [("Partial", false), ("class Partial", true)] {
        let source =
            format!("module Main where\nimport Prim (Int, {import})\nf :: Partial => Int\nf = 1\n");
        let sources = [("Main.purs", source.as_str())];
        let oracle = purs_sources_output(&format!("primitive-context-{accepted}"), &sources);
        assert_eq!(oracle.status.success(), accepted, "{oracle:?}");
        assert_eq!(psrs_driver::check_program(&sources).is_ok(), accepted);
    }
}

#[test]
fn explicit_class_export_categories_match_purs() {
    if !purs_available() {
        eprintln!("skipping: purs is not installed");
        return;
    }
    for (name, exports, declaration, code) in [
        ("class", "class C", "class C a", None),
        ("bare-class", "C", "class C a", Some("UnknownExport")),
        (
            "data-as-class",
            "class C",
            "data C = C",
            Some("UnknownExport"),
        ),
        ("data", "C(..)", "data C = C", None),
        (
            "class-constructors",
            "class C(..)",
            "class C a",
            Some("ErrorParsingModule"),
        ),
    ] {
        let source = format!("module Main ({exports}) where\n{declaration}\n");
        let sources = [("Main.purs", source.as_str())];
        let oracle = purs_sources_output(&format!("export-category-{name}"), &sources);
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
                    .any(|actual| actual == code)
            );
            assert!(
                ours.unwrap_err()
                    .iter()
                    .any(|e| e.diagnostic.code == Some(code))
            );
        }
    }
}

#[test]
fn introduction_multiplicity_and_scope_warnings_match_purs() {
    if !purs_available() {
        eprintln!("skipping: purs is not installed");
        return;
    }
    let a = "module A where\nvalue :: Int\nvalue = 1\nignored = 0\n";
    let b = "module B where\nvalue :: Int\nvalue = 2\n";
    let c = "module C (module A) where\nimport A\n";
    for (name, imports, local, expression, accepted) in [
        (
            "explicit-open",
            "import A (value)\nimport B",
            "",
            "value",
            true,
        ),
        (
            "two-explicit",
            "import A (value)\nimport B (value)",
            "",
            "value",
            false,
        ),
        (
            "local-open",
            "import A",
            "value :: Int\nvalue = 9",
            "value",
            true,
        ),
        (
            "local-explicit",
            "import A (value)",
            "value :: Int\nvalue = 9",
            "value",
            false,
        ),
        (
            "canonical-paths",
            "import A (value)\nimport C\nimport B",
            "",
            "value",
            true,
        ),
        (
            "two-explicit-paths",
            "import A (value)\nimport C (value)\nimport B",
            "",
            "value",
            false,
        ),
        (
            "duplicate-explicit",
            "import A (value)\nimport A (value)\nimport B",
            "",
            "value",
            false,
        ),
        (
            "shared-qualifier",
            "import A (value) as Q\nimport B as Q",
            "",
            "Q.value",
            true,
        ),
        (
            "hiding-is-open",
            "import A hiding (ignored)\nimport B",
            "",
            "value",
            false,
        ),
    ] {
        let main =
            format!("module Main where\n{imports}\n{local}\nmain :: Int\nmain = {expression}\n");
        let sources = [
            ("A.purs", a),
            ("B.purs", b),
            ("C.purs", c),
            ("Main.purs", main.as_str()),
        ];
        let oracle = purs_sources_output(&format!("provenance-{name}"), &sources);
        assert_eq!(oracle.status.success(), accepted, "{name}: {oracle:?}");
        let ours = psrs_driver::check_program_with_warnings(&sources);
        assert_eq!(ours.is_ok(), accepted, "{name}: {ours:?}");
        if accepted {
            assert!(
                purs_error_codes(&oracle)
                    .iter()
                    .any(|code| code == "ScopeShadowing"),
                "{name}: {oracle:?}"
            );
            let warnings = ours.unwrap();
            assert!(
                warnings.iter().any(|warning| {
                    warning.diagnostic.code == Some("ScopeShadowing")
                        && warning.diagnostic.stage == "P3 resolve"
                        && warning.source == psrs_driver::DiagnosticOrigin::Source(3)
                }),
                "{name}: {warnings:?}"
            );
        } else {
            assert!(
                purs_error_codes(&oracle)
                    .iter()
                    .any(|code| code == "ScopeConflict"),
                "{name}: {oracle:?}"
            );
            assert!(
                ours.unwrap_err()
                    .iter()
                    .any(|error| error.diagnostic.code == Some("ScopeConflict")),
                "{name}"
            );
        }
    }
}

#[test]
fn class_and_data_exports_coexist_at_their_checked_use_sites() {
    if !purs_available() {
        eprintln!("skipping: purs is not installed");
        return;
    }
    let sources = [
        (
            "Dependency.purs",
            "module Dependency where\nclass Token a where\n  method :: a -> a\ninstance tokenInt :: Token Int where\n  method x = x\n",
        ),
        (
            "Local.purs",
            "module Local (module D, module Local) where\nimport Dependency as D\ndata Token = LocalToken Int\n",
        ),
        (
            "Main.purs",
            "module Main where\nimport Local\nuse :: Token -> Token\nuse (LocalToken n) = LocalToken (method n)\nvalue = use (LocalToken 42)\n",
        ),
    ];
    let oracle = purs_sources_output("class-data-namespace-use", &sources);
    assert!(oracle.status.success(), "{oracle:?}");
    let ours = psrs_driver::check_program(&sources);
    assert!(ours.is_ok(), "{ours:?}");
}
