use super::*;

#[test]
fn module_extraction_uses_selected_definitions_and_preserves_constructor_filters() {
    if !purs_available() {
        return;
    }
    let a = "module A where\nvalue :: Int\nvalue = 1\ndata T = A | B\n";
    for (label, imports, declarations, value_owner, type_owner, constructors) in [
        (
            "local-value",
            "import A",
            "value :: Int\nvalue = 2",
            1,
            0,
            vec!["A", "B"],
        ),
        ("local-type", "import A", "data T = L", 0, 1, vec![]),
        (
            "local-constructor",
            "import A",
            "data U = A",
            0,
            0,
            vec!["B"],
        ),
        (
            "qualified-value",
            "import A as Q",
            "value :: Int\nvalue = 2",
            0,
            0,
            vec!["A", "B"],
        ),
        (
            "repeated-filter",
            "import A (value, T)\nimport A (T(..))",
            "",
            0,
            0,
            vec!["A", "B"],
        ),
        (
            "merged-filter",
            "import A (value, T(A))\nimport A (T(B))",
            "",
            0,
            0,
            vec!["A", "B"],
        ),
    ] {
        let exported_module = if label == "qualified-value" { "Q" } else { "A" };
        let local =
            format!("module Local (module {exported_module}) where\n{imports}\n{declarations}\n");
        let sources = [("A.purs", a), ("Local.purs", local.as_str())];
        let oracle = purs_sources_output(&format!("module-extraction-{label}"), &sources);
        assert!(oracle.status.success(), "{label}: {oracle:?}");
        let ours = psrs_driver::check_program(&sources);
        assert!(ours.is_ok(), "{label}: {ours:?}");
        let ours = psrs_driver::resolve_program_sources(&sources).unwrap();
        let exports = ours[1].exports.as_ref().unwrap();
        let value = exports
            .values
            .iter()
            .find(|value| value.name == "value")
            .unwrap();
        assert_eq!(
            value.defined_in,
            psrs_hir::DefinitionOrigin::Source(psrs_hir::ModuleId(value_owner)),
            "{label}"
        );
        let ty = exports.types.iter().find(|ty| ty.name == "T").unwrap();
        assert_eq!(
            ty.defined_in,
            psrs_hir::DefinitionOrigin::Source(psrs_hir::ModuleId(type_owner)),
            "{label}"
        );
        let mut exported_constructors: Vec<_> = exports
            .values
            .iter()
            .filter(|value| value.namespace == psrs_hir::Namespace::Constructor)
            .map(|value| value.name.as_str())
            .collect();
        exported_constructors.sort();
        assert_eq!(exported_constructors, constructors, "{label}");
        assert_eq!(
            ty.constructors.as_ref().map_or(0, Vec::len),
            constructors.len(),
            "{label}"
        );
    }
}
