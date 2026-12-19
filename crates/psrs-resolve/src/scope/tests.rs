use super::*;
use psrs_hir::{BuiltinType, ModuleId, SymbolId, TypeId, TypeReference};

fn name(namespace: Namespace) -> ScopedName {
    ScopedName {
        namespace,
        qualifier: None,
        name: "same".into(),
    }
}

fn value(origin: u32, provenance: Provenance, span: u32) -> Introduction {
    Introduction {
        member: ResolvedName::Value(SymbolId::new(ModuleId(origin), 0)),
        fixity: None,
        defined_in: DefinitionOrigin::Source(ModuleId(origin)),
        introduced_by: format!("Module{origin}"),
        provenance,
        span: TextRange::new(span, span + 1),
    }
}

#[test]
fn repeated_canonical_paths_are_unique_until_another_origin_competes() {
    let key = name(Namespace::Value);
    let mut scope = Scope::default();
    for _ in 0..2 {
        scope
            .introduce(key.clone(), value(1, Provenance::Explicit, 1))
            .unwrap();
    }
    assert!(matches!(scope.select(&key), Selection::Unique(_)));
    scope
        .introduce(key.clone(), value(2, Provenance::Implicit, 2))
        .unwrap();
    assert!(matches!(scope.select(&key), Selection::Conflict(entries) if entries.len() == 3));
}

#[test]
fn selection_counts_introductions_instead_of_ranking_local_over_explicit() {
    for (first, second, shadowing) in [
        (Provenance::Local, Provenance::Implicit, true),
        (Provenance::Explicit, Provenance::Implicit, true),
        (Provenance::Local, Provenance::Explicit, false),
        (Provenance::Explicit, Provenance::Explicit, false),
        (Provenance::Implicit, Provenance::Implicit, false),
        (Provenance::Prim, Provenance::Implicit, true),
    ] {
        let key = name(Namespace::Value);
        let mut scope = Scope::default();
        scope.introduce(key.clone(), value(1, first, 1)).unwrap();
        scope.introduce(key.clone(), value(2, second, 8)).unwrap();
        if shadowing {
            assert!(
                matches!(scope.select(&key), Selection::Shadowing { winner, implicit_span, .. }
                if winner.defined_in == DefinitionOrigin::Source(ModuleId(1)) && implicit_span == TextRange::new(8, 9))
            );
        } else {
            assert!(matches!(scope.select(&key), Selection::Conflict(_)));
        }
    }
}

#[test]
fn qualifiers_and_class_type_names_are_distinct_scope_keys() {
    let mut scope = Scope::default();
    for (member, origin) in [
        (
            ResolvedName::Type(TypeReference::Named(TypeId::new(ModuleId(1), 0))),
            1,
        ),
        (ResolvedName::Class(TypeId::new(ModuleId(2), 0)), 2),
    ] {
        let key = name(member.namespace());
        let mut entry = value(origin, Provenance::Implicit, 1);
        entry.member = member;
        scope.introduce(key.clone(), entry).unwrap();
        assert!(matches!(scope.select(&key), Selection::Unique(_)));
    }
    let mut qualified = name(Namespace::Type);
    qualified.qualifier = Some("Elsewhere".into());
    assert_eq!(scope.select(&qualified), Selection::Missing);
}

#[test]
fn compiler_interfaces_with_shared_target_ids_keep_their_own_origins() {
    let key = name(Namespace::Value);
    let mut scope = Scope::default();
    for module in ["Compiler.First", "Compiler.Second"] {
        let mut entry = value(1, Provenance::Implicit, 1);
        entry.defined_in = DefinitionOrigin::CompilerModule(module.into());
        scope.introduce(key.clone(), entry).unwrap();
    }
    assert!(matches!(scope.select(&key), Selection::Conflict(_)));
}

#[test]
fn equal_alias_targets_do_not_erase_distinct_defining_origins() {
    let key = name(Namespace::TypeOperator);
    let mut scope = Scope::default();
    for origin in [3, 4] {
        let mut entry = value(origin, Provenance::Implicit, origin);
        entry.member = ResolvedName::TypeOperator(TypeReference::Builtin(BuiltinType::Function));
        entry.fixity = Some(Fixity {
            namespace: FixityNamespace::Type,
            operator: key.name.clone(),
            target: FixityTarget::Type(TypeReference::Builtin(BuiltinType::Function)),
            target_name: "Function".into(),
            defined_in: entry.defined_in.clone(),
            associativity: psrs_hir::Associativity::Right,
            precedence: origin,
            span: TextRange::new(20, 30),
        });
        scope.introduce(key.clone(), entry).unwrap();
    }
    assert!(matches!(scope.select(&key), Selection::Conflict(_)));
}

#[test]
fn invalid_metadata_is_rejected_without_changing_the_prior_scope() {
    let key = name(Namespace::Value);
    let mut scope = Scope::default();
    scope
        .introduce(key.clone(), value(1, Provenance::Explicit, 1))
        .unwrap();
    let mut inconsistent = value(1, Provenance::Explicit, 2);
    inconsistent.member = ResolvedName::Value(SymbolId::new(ModuleId(1), 99));
    assert!(matches!(
        scope.introduce(key.clone(), inconsistent),
        Err(InvalidIntroduction::InconsistentDefinition { .. })
    ));
    let mut wrong_namespace = value(2, Provenance::Implicit, 3);
    wrong_namespace.member = ResolvedName::Class(TypeId::new(ModuleId(2), 0));
    assert!(matches!(
        scope.introduce(key.clone(), wrong_namespace),
        Err(InvalidIntroduction::NamespaceMismatch { .. })
    ));
    assert!(matches!(scope.select(&key), Selection::Unique(_)));
}

#[test]
fn hiding_remains_an_implicit_introduction_for_selection() {
    assert_eq!(Provenance::from(ImportKind::Hiding), Provenance::Implicit);
    assert_eq!(Provenance::from(ImportKind::Implicit), Provenance::Implicit);
    assert_eq!(Provenance::from(ImportKind::Explicit), Provenance::Explicit);
}

#[test]
fn operator_selection_retains_attributes_and_checks_all_metadata_before_mutation() {
    let key = name(Namespace::TypeOperator);
    let mut explicit = value(1, Provenance::Explicit, 1);
    explicit.member = ResolvedName::TypeOperator(TypeReference::Builtin(BuiltinType::Function));
    explicit.fixity = Some(Fixity {
        namespace: FixityNamespace::Type,
        operator: key.name.clone(),
        target: FixityTarget::Type(TypeReference::Builtin(BuiltinType::Function)),
        target_name: "Function".into(),
        defined_in: explicit.defined_in.clone(),
        associativity: psrs_hir::Associativity::Right,
        precedence: 4,
        span: TextRange::new(20, 30),
    });
    let mut scope = Scope::default();
    scope.introduce(key.clone(), explicit.clone()).unwrap();
    let mut implicit = explicit.clone();
    implicit.provenance = Provenance::Implicit;
    implicit.defined_in = DefinitionOrigin::Source(ModuleId(2));
    implicit.fixity.as_mut().unwrap().defined_in = implicit.defined_in.clone();
    implicit.fixity.as_mut().unwrap().precedence = 8;
    scope.introduce(key.clone(), implicit).unwrap();
    assert!(
        matches!(scope.select(&key), Selection::Shadowing { winner, .. }
        if winner.fixity.as_ref().unwrap().precedence == 4)
    );
    for invalid in 0..4 {
        let mut malformed = explicit.clone();
        match invalid {
            0 => malformed.fixity = None,
            1 => {
                malformed.fixity.as_mut().unwrap().target =
                    FixityTarget::Type(TypeReference::Builtin(BuiltinType::Int))
            }
            2 => {
                malformed.fixity.as_mut().unwrap().defined_in =
                    DefinitionOrigin::Source(ModuleId(99))
            }
            _ => malformed.fixity.as_mut().unwrap().precedence = 9,
        }
        assert!(scope.introduce(key.clone(), malformed).is_err());
        assert!(
            matches!(scope.select(&key), Selection::Shadowing { candidates, .. } if candidates.len() == 2)
        );
    }
}

#[test]
fn canonical_definition_metadata_is_checked_across_qualified_views() {
    let mut key = name(Namespace::TypeOperator);
    key.qualifier = Some("First".into());
    let mut entry = value(1, Provenance::Implicit, 1);
    entry.member = ResolvedName::TypeOperator(TypeReference::Builtin(BuiltinType::Function));
    entry.fixity = Some(Fixity {
        namespace: FixityNamespace::Type,
        operator: key.name.clone(),
        target: FixityTarget::Type(TypeReference::Builtin(BuiltinType::Function)),
        target_name: "Function".into(),
        defined_in: entry.defined_in.clone(),
        associativity: psrs_hir::Associativity::Right,
        precedence: 4,
        span: TextRange::new(20, 30),
    });
    let mut scope = Scope::default();
    scope.introduce(key.clone(), entry.clone()).unwrap();
    let second = ScopedName {
        qualifier: Some("Second".into()),
        ..key.clone()
    };
    let mut inconsistent = entry.clone();
    inconsistent.fixity.as_mut().unwrap().precedence = 8;
    assert!(matches!(
        scope.introduce(second.clone(), inconsistent),
        Err(InvalidIntroduction::InconsistentFixity { .. })
    ));
    assert_eq!(scope.select(&second), Selection::Missing);
    let mut inconsistent = entry.clone();
    inconsistent.member = ResolvedName::TypeOperator(TypeReference::Builtin(BuiltinType::Int));
    inconsistent.fixity.as_mut().unwrap().target =
        FixityTarget::Type(TypeReference::Builtin(BuiltinType::Int));
    assert!(matches!(
        scope.introduce(second.clone(), inconsistent),
        Err(InvalidIntroduction::InconsistentDefinition { .. })
    ));
    assert_eq!(scope.select(&second), Selection::Missing);
    let mut same_definition = entry;
    same_definition.span = TextRange::new(40, 50);
    same_definition.introduced_by = "AnotherFacade".into();
    scope.introduce(second.clone(), same_definition).unwrap();
    for view in [&key, &second] {
        assert!(matches!(scope.select(view), Selection::Unique(entry)
            if entry.fixity.as_ref().unwrap().precedence == 4));
    }
}
