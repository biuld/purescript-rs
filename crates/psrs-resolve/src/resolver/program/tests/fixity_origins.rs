use super::*;
use psrs_hir::{DefinitionOrigin, FixityTarget};

#[test]
fn distinct_operator_aliases_keep_their_owners_through_facades() {
    let base = module("Base", vec![], None, vec![value("answer", integer("42"))]);
    let alias_module = |owner: &str, precedence| {
        let mut alias = module(owner, vec![import_as("Base", "B")], None, vec![]);
        let mut declaration = fixity("B.answer", "<+>");
        declaration.precedence = precedence;
        alias.fixities.push(declaration);
        alias
    };
    let facade = module(
        "Facade",
        vec![import("Left")],
        Some(ast::ExportList {
            items: vec![ast::ExportRef::Module(name("Left"))],
            span: TextRange::new(0, 20),
        }),
        vec![],
    );
    let main = module(
        "Main",
        vec![import_as("Facade", "L"), import_as("Right", "R")],
        None,
        vec![value("main", integer("0"))],
    );
    let resolved = resolve_program(vec![
        base,
        alias_module("Left", 3),
        alias_module("Right", 7),
        facade,
        main,
    ])
    .unwrap();
    let left = &resolved[4].imports[0].fixities[0];
    let right = &resolved[4].imports[1].fixities[0];
    assert_eq!(
        left.target,
        FixityTarget::Value(SymbolId::new(ModuleId(0), 0))
    );
    assert_eq!(left.target, right.target);
    assert_eq!(left.defined_in, DefinitionOrigin::Source(ModuleId(1)));
    assert_eq!(right.defined_in, DefinitionOrigin::Source(ModuleId(2)));
    assert_eq!(left.precedence, 3);
    assert_eq!(right.precedence, 7);
    assert!(
        resolved[3].fixities.is_empty(),
        "a reexport does not redeclare an alias"
    );
    for module in &resolved {
        module.verify().unwrap();
    }

    let mut malformed = resolved[1].clone();
    malformed.fixities[0].defined_in = DefinitionOrigin::Source(ModuleId(0));
    let errors = malformed
        .verify()
        .expect_err("target ownership cannot replace alias ownership");
    assert!(errors.iter().any(|error| {
        error.message == "local fixity alias belongs to a different defining origin"
            && error.span == malformed.fixities[0].span
    }));
}
