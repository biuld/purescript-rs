use super::*;
use psrs_hir::ImportKind;

#[test]
fn identical_imported_members_retain_distinct_source_introductions() {
    let a = module("A", vec![], None, vec![value("answer", integer("42"))]);
    let b = module(
        "B",
        vec![],
        None,
        vec![
            value("answer", integer("19")),
            value("ignored", integer("0")),
        ],
    );
    let main = module(
        "Main",
        vec![
            import("A"),
            import_list("A", vec![import_value("answer")], false),
            import_list("A", vec![import_value("answer")], false),
            import_as("A", "Qualified"),
            import_list("B", vec![import_value("ignored")], true),
        ],
        None,
        vec![value("main", integer("0"))],
    );
    let resolved = resolve_program(vec![a, b, main]).unwrap();
    let imports = &resolved[2].imports;
    assert_eq!(imports.len(), 5, "repeated introductions must survive");
    assert_eq!(
        imports.iter().map(|i| i.kind).collect::<Vec<_>>(),
        [
            ImportKind::Implicit,
            ImportKind::Explicit,
            ImportKind::Explicit,
            ImportKind::Implicit,
            ImportKind::Hiding,
        ]
    );
    assert_eq!(imports[0].symbols[0].symbol, imports[1].symbols[0].symbol);
    assert_eq!(imports[1].symbols, imports[2].symbols);
    assert_eq!(imports[3].alias.as_deref(), Some("Qualified"));
    assert_eq!(imports[4].symbols.len(), 1);
    assert_eq!(imports[4].symbols[0].external_name, "answer");
}
