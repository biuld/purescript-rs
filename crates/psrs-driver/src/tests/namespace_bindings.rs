use super::*;

#[test]
fn class_and_type_with_the_same_name_execute_through_each_import_form() {
    let dependency = include_str!("../../tests/fixtures/namespace_dependency.purs");
    let local = include_str!("../../tests/fixtures/namespace_facade.purs");
    for (import, prefix) in [
        ("import Local", ""),
        ("import Local (class Token, Token(..), method)", ""),
        ("import Local as L", "L."),
    ] {
        let main = format!(
            r"module Main where
{import}
use :: forall a. {prefix}Token a => {prefix}Token a -> {prefix}Token a
use ({prefix}LocalToken n) = {prefix}LocalToken ({prefix}method n)
main = case use ({prefix}LocalToken 42) of
  {prefix}LocalToken n -> n
"
        );
        let sources = [
            ("Dependency.purs", dependency),
            ("Local.purs", local),
            ("Main.purs", main.as_str()),
        ];
        let resolved = resolve_program_sources(&sources).unwrap();
        let imported = &resolved[2].imports[0];
        for (namespace, owner) in [
            (psrs_hir::Namespace::Class, 0),
            (psrs_hir::Namespace::Type, 1),
        ] {
            let ty = imported
                .types
                .iter()
                .find(|ty| ty.name == "Token" && ty.namespace == namespace)
                .unwrap();
            assert_eq!(
                ty.defined_in,
                psrs_hir::DefinitionOrigin::Source(psrs_hir::ModuleId(owner))
            );
        }
        for (name, namespace, owner) in [
            ("LocalToken", psrs_hir::Namespace::Constructor, 1),
            ("method", psrs_hir::Namespace::Value, 0),
        ] {
            let value = imported
                .symbols
                .iter()
                .find(|value| value.local_name == name)
                .unwrap();
            assert_eq!(value.namespace, namespace);
            assert_eq!(
                value.defined_in,
                psrs_hir::DefinitionOrigin::Source(psrs_hir::ModuleId(owner))
            );
        }
        let Some(output) = run_program_with_wasmtime(&sources) else {
            return;
        };
        assert_eq!(output.status.code(), Some(43), "{output:?}");
    }
}

#[test]
fn compiler_facades_preserve_primitive_origins_instead_of_shared_module_ids() {
    use psrs_hir::{DefinitionOrigin, Namespace};
    let resolved = resolve_program_sources(&[
        (
            "Facade.purs",
            "module Facade (module C) where\nimport Safe.Coerce as C\n",
        ),
        (
            "Main.purs",
            "module Main where\nimport Facade as F\nimport Prim.Coerce as P\nmain = 0\n",
        ),
    ])
    .unwrap();
    let imports = &resolved[1].imports;
    let class = |import: &psrs_hir::Import| {
        import
            .types
            .iter()
            .find(|ty| ty.name == "Coercible" && ty.namespace == Namespace::Class)
            .unwrap()
            .clone()
    };
    let facade = class(&imports[0]);
    let primitive = class(&imports[1]);
    assert_eq!(facade.reference, primitive.reference);
    assert_eq!(
        facade.defined_in,
        DefinitionOrigin::CompilerModule("Prim.Coerce".into())
    );
    assert_eq!(facade.defined_in, primitive.defined_in);
    let coerce = imports[0]
        .symbols
        .iter()
        .find(|value| value.local_name == "coerce")
        .unwrap();
    assert_eq!(
        coerce.defined_in,
        DefinitionOrigin::CompilerModule("Safe.Coerce".into())
    );

    let resolved = resolve_program_sources(&[
        ("Data.Unit.purs", "module Data.Unit (Unit, unit) where\n"),
        (
            "Main.purs",
            "module Main where\nimport Data.Unit (Unit, unit)\nmain = 0\n",
        ),
    ])
    .unwrap();
    let import = &resolved[1].imports[0];
    assert_eq!(
        import.types[0].defined_in,
        DefinitionOrigin::BuiltinType(psrs_hir::BuiltinType::Unit)
    );
    assert_eq!(
        import.symbols[0].defined_in,
        DefinitionOrigin::Intrinsic(psrs_hir::Intrinsic::Unit)
    );
}
