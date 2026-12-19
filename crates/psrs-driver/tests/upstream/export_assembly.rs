use super::*;

#[test]
fn explicit_export_filters_require_a_local_declaration() {
    if !purs_available() {
        return;
    }
    for (export, declaration) in [
        ("value", "value x = x"),
        ("T", "data T = C"),
        ("class C", "class C a"),
        ("(+++)", "value x = x\ninfixr 3 value as +++"),
        ("type (+++)", "type T a = a\ninfixr 3 type T as +++"),
    ] {
        let library = format!("module A where\n{declaration}\n");
        let facade = format!("module Local ({export}) where\nimport A\n");
        let sources = [
            ("A.purs", library.as_str()),
            ("Local.purs", facade.as_str()),
        ];
        let oracle = purs_sources_output(&format!("explicit-export-filter-{export}"), &sources);
        assert!(!oracle.status.success(), "{oracle:?}");
        assert!(
            purs_error_codes(&oracle)
                .iter()
                .any(|code| code == "UnknownExport")
        );
        let errors = psrs_driver::resolve_program_sources(&sources).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| error.diagnostic.code == Some("UnknownExport")),
            "{errors:?}"
        );
    }
}

#[test]
fn type_class_export_assembly_preserves_modes_and_module_order() {
    if !purs_available() {
        return;
    }
    let class = "module A where\nclass X\n";
    let data = "module B where\ndata X\n";
    for (name, declaration, imports, exports, accepted) in [
        (
            "class-then-type",
            "",
            "import A as A\nimport B as B",
            "module A, module B",
            false,
        ),
        (
            "type-then-class",
            "",
            "import A as A\nimport B as B",
            "module B, module A",
            true,
        ),
        (
            "shared-alias",
            "",
            "import A as Q\nimport B as Q",
            "module Q",
            true,
        ),
        (
            "local-class-last",
            "class X",
            "import B as B",
            "module B, module Local",
            true,
        ),
        (
            "local-class-first",
            "class X",
            "import B as B",
            "module Local, module B",
            false,
        ),
        (
            "local-type-last",
            "data X",
            "import A as A",
            "module A, module Local",
            true,
        ),
        (
            "local-type-first",
            "data X",
            "import A as A",
            "module Local, module A",
            true,
        ),
    ] {
        let local = format!("module Local ({exports}) where\n{imports}\n{declaration}\n");
        let sources = [
            ("A.purs", class),
            ("B.purs", data),
            ("Local.purs", local.as_str()),
        ];
        let oracle = purs_sources_output(&format!("export-assembly-{name}"), &sources);
        assert_eq!(oracle.status.success(), accepted, "{name}: {oracle:?}");
        let ours = psrs_driver::resolve_program_sources(&sources);
        assert_eq!(ours.is_ok(), accepted, "{name}: {:?}", ours.as_ref().err());
        if !accepted {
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
