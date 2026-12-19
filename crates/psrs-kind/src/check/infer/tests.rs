use super::*;

#[test]
fn publication_reports_missing_sort_at_the_declaration_and_omits_the_schema() {
    let modules = crate::tests::resolve_program(&[(
        "Main.purs",
        "module Main where\ndata Proxy a = Proxy\n",
    )]);
    let declaration = &modules[0].types[0];
    let mut checker = Checker::for_program(&modules);
    checker.run();
    assert!(checker.errors.is_empty(), "{:?}", checker.errors);
    let missing = checker.state.fresh();
    checker
        .schemes
        .insert(declaration.id, KindScheme::monomorphic(missing));
    let environment = checker.checked_environment(HashMap::new());
    assert!(!environment.kinds.contains_key(&declaration.id));
    assert!(checker.errors.iter().any(|error| {
        error.code == "InvalidHir"
            && error.origin == modules[0].id
            && error.span == declaration.span
    }));
}

#[test]
fn imported_nested_quantifiers_enter_a_fresh_solver_namespace() {
    let modules = crate::tests::resolve_program(&[("Main.purs", "module Main where\n")]);
    let imported = TypeId::new(hir::ModuleId(8), 0);
    let environment = CheckedKindEnv {
        kinds: HashMap::from([(
            imported,
            KindScheme::monomorphic(Kind::Function(
                Box::new(Kind::ForAll {
                    variable: 1,
                    visible: false,
                    kind: Box::new(type_kind()),
                    body: Box::new(Kind::Function(
                        Box::new(Kind::Variable(1)),
                        Box::new(type_kind()),
                    )),
                }),
                Box::new(type_kind()),
            )),
        )]),
        ..CheckedKindEnv::default()
    };
    let mut checker = Checker::for_module(&modules[0], &environment);
    let old = checker.fresh();
    checker
        .state
        .unify(
            old,
            Kind::Builtin(hir::BuiltinType::Int),
            TextRange::new(0, 1),
        )
        .unwrap();
    let kind = checker.instantiate_named(imported, modules[0].span);
    let Kind::Function(parameter, _) = kind else {
        unreachable!()
    };
    let Kind::ForAll { variable, body, .. } = *parameter else {
        unreachable!()
    };
    assert_ne!(variable, 1);
    assert!(checker.state.is_rigid(variable));
    assert_eq!(checker.state.variable_kind(variable), Some(type_kind()));
    assert_eq!(
        *body,
        Kind::Function(Box::new(Kind::Variable(variable)), Box::new(type_kind()))
    );
}

#[test]
fn declared_uses_copy_symbol_binders_but_keep_unquantified_live_cells() {
    let modules = crate::tests::resolve_program(&[("Main.purs", "module Main where\n")]);
    let mut checker = Checker::for_program(&modules);
    let parameter = checker.state.fresh();
    let Kind::Variable(id) = parameter else {
        unreachable!()
    };
    let shared = checker.fresh();
    let scheme = KindScheme {
        variables: vec![id],
        binders: vec![KindBinder {
            variable: id,
            kind: Kind::Builtin(hir::BuiltinType::Symbol),
        }],
        kind: Kind::Function(Box::new(Kind::Variable(id)), Box::new(shared.clone())),
    };
    let kind = checker.instantiate_declared_scheme(&scheme, modules[0].span);
    let Kind::Function(parameter, result) = kind else {
        unreachable!()
    };
    let Kind::Variable(fresh) = *parameter else {
        unreachable!()
    };
    assert_ne!(fresh, id);
    assert_eq!(
        checker.state.variable_kind(fresh),
        Some(Kind::Builtin(hir::BuiltinType::Symbol))
    );
    assert_eq!(*result, shared);
}

#[test]
fn inferred_uses_preserve_guarded_variables_in_sort_dependencies() {
    let modules = crate::tests::resolve_program(&[("Main.purs", "module Main where\n")]);
    let mut checker = Checker::for_program(&modules);
    let guarded = checker.fresh();
    let Kind::Variable(guarded_id) = guarded else {
        unreachable!()
    };
    checker.guarded_kinds.push(guarded_id);
    let value = checker.state.fresh_with_kind(guarded.clone());
    let copied = checker.instantiate_inferred(&KindScheme::monomorphic(value.clone()));
    assert_ne!(value, copied);
    let Kind::Variable(copied) = copied else {
        unreachable!()
    };
    assert_eq!(checker.state.variable_kind(copied), Some(guarded));
}

#[test]
fn inferred_nested_forall_sorts_are_checked_before_schema_generalization() {
    for declaration in [
        "data A (a :: forall k. k -> Type) = A",
        "data A :: (forall k. k -> Type) -> Type\ndata A a = A",
    ] {
        let source = format!("module Main where\n{declaration}\n");
        let modules = crate::tests::resolve_program(&[("Main.purs", &source)]);
        let (environment, errors) = crate::check_program(&modules);
        assert!(errors.is_empty(), "{errors:?}");
        let scheme = environment.kind_scheme(modules[0].types[0].id).unwrap();
        assert!(scheme.variables.is_empty(), "{scheme:?}");
        let Kind::Function(parameter, _) = &scheme.kind else {
            panic!("{scheme:?}");
        };
        let Kind::ForAll { kind, .. } = parameter.as_ref() else {
            panic!("{parameter:?}");
        };
        assert_eq!(kind.as_ref(), &type_kind());
    }
}

#[test]
fn source_kind_elaboration_retains_unused_predicate_arguments_and_rolls_back() {
    let class = TypeId::new(hir::ModuleId(0), 0);
    let schemes = HashMap::from([(
        class,
        KindScheme {
            variables: vec![0],
            binders: vec![KindBinder {
                variable: 0,
                kind: Kind::Builtin(hir::BuiltinType::Symbol),
            }],
            kind: crate::constraint_kind(),
        },
    )]);
    let local = HashMap::from([(class, hir::ModuleId(0))]);
    let mut state = KindState::default();
    let span = TextRange::new(3, 9);
    let input = Kind::Constrained {
        constraints: vec![crate::KindConstraint {
            class_id: class,
            kind_arguments: vec![],
            arguments: vec![],
            span,
        }],
        body: Box::new(type_kind()),
    };
    let output = crate::semantic::elaborate::elaborate_source_kind(
        &mut state, &input, &schemes, &local, span,
    )
    .unwrap();
    let Kind::Constrained { constraints, .. } = output else {
        panic!()
    };
    assert_eq!(constraints[0].span, span);
    assert_eq!(constraints[0].kind_arguments.len(), 1);
    let Kind::Variable(id) = constraints[0].kind_arguments[0] else {
        panic!()
    };
    assert_eq!(
        state.variable_kind(id),
        Some(Kind::Builtin(hir::BuiltinType::Symbol))
    );
    let before = state.clone();
    assert!(
        crate::semantic::elaborate::elaborate_source_kind(
            &mut state,
            &Kind::Function(
                Box::new(Kind::SymbolLiteral("wrong-sort".into())),
                Box::new(type_kind())
            ),
            &schemes,
            &local,
            span,
        )
        .is_err()
    );
    assert_eq!(state, before);
}

#[test]
fn imported_aliases_publish_the_inferred_sort_of_inner_binders() {
    let modules = crate::tests::resolve_program(&[
        (
            "Defs.purs",
            "module Defs where\ntype Poly = forall k. k -> Type\n",
        ),
        (
            "Main.purs",
            "module Main where\nimport Defs (Poly)\ndata A (a :: Poly) = A\n",
        ),
    ]);
    let (env, diagnostics) = crate::check_program(&modules);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let scheme = env.kind_scheme(modules[1].types[0].id).unwrap();
    assert!(scheme.variables.is_empty(), "{scheme:?}");
    let Kind::Function(parameter, _) = &scheme.kind else {
        panic!("{scheme:?}")
    };
    let Kind::ForAll { kind, .. } = parameter.as_ref() else {
        panic!()
    };
    assert_eq!(kind.as_ref(), &type_kind());
    assert!(crate::check_module(&modules[1], &env).is_empty());
}

#[test]
fn quantification_evidence_is_retained_before_invalid_schema_publication() {
    let source =
        include_str!("../../../../../tests/upstream/failing/QuantificationCheckFailure.purs");
    let modules = crate::tests::resolve_program(&[("Main.purs", source)]);
    let declaration = modules[0]
        .types
        .iter()
        .find(|declaration| declaration.name == "T")
        .unwrap();
    let mut checker = Checker::for_program(&modules);
    checker.build_schemes();
    let scheme = &checker.schemes[&declaration.id];
    let implicit = scheme.binders.first().unwrap();
    assert!(!scheme.variables.contains(&implicit.variable), "{scheme:?}");
    let mut mentions_explicit = false;
    crate::visit_free_variables(&implicit.kind, |id| {
        mentions_explicit |= scheme.variables.contains(&id)
    });
    assert!(mentions_explicit, "{scheme:?}");
    assert!(
        checker
            .errors
            .iter()
            .any(|error| error.code == QUANTIFICATION_CHECK_FAILURE_IN_KIND)
    );
}

#[test]
fn failed_schema_cannot_be_republished_by_missing_head_recovery() {
    let source =
        "module Main where\ndata Bad (a :: \"wrong-sort\") = Bad\nvalue :: Bad Int\nvalue = Bad\n";
    let modules = crate::tests::resolve_program(&[("Main.purs", source)]);
    let (environment, errors) = crate::check_program(&modules);
    assert!(errors.iter().any(|error| error.code == KINDS_DO_NOT_UNIFY));
    assert!(environment.kind_scheme(modules[0].types[0].id).is_none());
}
