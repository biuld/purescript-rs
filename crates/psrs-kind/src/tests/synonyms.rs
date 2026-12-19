use super::*;

#[test]
fn kind_equations_survive_instantiation_between_declaration_groups() {
    check_ok(
        "module Main where\ntype Id a = a\ndata Proxy a = Proxy\n\
         data Annotated (a :: Id Type) = Annotated\n\
         data Mixed = Mixed (Proxy (Id \"foo\")) (Proxy (Id Int))\n",
    );
}

#[test]
fn kind_ascriptions_preserve_their_values_and_literal_parameter_contracts() {
    check_ok(
        "module Main where\ndata K (s :: Symbol) = K\n\
        data P (a :: (K :: Symbol -> Type) \"foo\") = P\n\
        value :: forall (a :: K \"foo\"). P a\nvalue = P\n",
    );
    check_ok(
        "module Main where\ndata P (a :: (Int :: Type)) = P\n\
        value :: P 1\nvalue = P\n",
    );
    let errors = check(
        "module Main where\ndata P (a :: (Int :: Type)) = P\n\
        value :: P Int\nvalue = P\n",
    );
    assert!(codes(&errors).contains(&"KindsDoNotUnify"), "{errors:?}");
}

#[test]
fn canonical_kind_denotation_rejects_remaining_partial_aliases() {
    let module = resolve("module Main where\ntype Id a = a\n");
    let (environment, errors) = check_env(std::slice::from_ref(&module));
    assert!(errors.is_empty(), "{errors:?}");
    let expression = psrs_hir::Type {
        kind: psrs_hir::TypeKind::Named(module.types[0].id),
        span: psrs_span::TextRange::new(10, 20),
    };
    let mut state = crate::KindState::default();
    let mut scope = crate::KindScope::new(&mut state);
    let error = crate::denote_kind(&expression, &mut scope, &environment).unwrap_err();
    assert_eq!(error.code, "PartiallyAppliedSynonym");
    assert_eq!(error.official_error_code(), Some("PartiallyAppliedSynonym"));
    assert_eq!(error.span, expression.span);
}

#[test]
fn missing_alias_bodies_are_errors_in_both_production_and_denotation() {
    let mut modules = resolve_program(&[
        ("Alias.purs", "module Alias where\ntype Id a = a\n"),
        (
            "Main.purs",
            "module Main where\nimport Alias (Id)\ndata P (a :: Id Type) = P\n",
        ),
    ]);
    modules[0].types[0].body = None;
    let (environment, errors) = check_env(&modules);
    assert!(
        errors
            .iter()
            .any(|error| error.origin == psrs_hir::ModuleId(0) && error.code == "InvalidHir"),
        "{errors:?}"
    );
    let annotation = modules[1].types[0].parameters[0].kind.as_ref().unwrap();
    let mut state = crate::KindState::default();
    let mut scope = crate::KindScope::new(&mut state);
    let error = crate::denote_kind(annotation, &mut scope, &environment).unwrap_err();
    assert_eq!(error.code, "InvalidHir");
    assert_eq!(error.span, annotation.span);
}

#[test]
fn kind_alias_substitution_preserves_free_variables_under_forall() {
    let module = resolve("module Main where\ntype Alias a = forall b. a -> b\n");
    let (environment, errors) = check_env(std::slice::from_ref(&module));
    assert!(errors.is_empty(), "{errors:?}");
    let span = psrs_span::TextRange::new(10, 20);
    let node = |kind| psrs_hir::Type { kind, span };
    let expression = node(psrs_hir::TypeKind::Application(
        Box::new(node(psrs_hir::TypeKind::Named(module.types[0].id))),
        Box::new(node(psrs_hir::TypeKind::Variable("b".into()))),
    ));
    let mut state = crate::KindState::default();
    let mut scope = crate::KindScope::new(&mut state);
    scope.bind(
        "b".into(),
        crate::Kind::Builtin(psrs_hir::BuiltinType::Symbol),
    );
    let kind = crate::denote_kind(&expression, &mut scope, &environment).unwrap();
    let crate::Kind::ForAll { variable, body, .. } = kind else {
        panic!("{kind:?}")
    };
    assert_eq!(
        *body,
        crate::Kind::Function(
            Box::new(crate::Kind::Builtin(psrs_hir::BuiltinType::Symbol)),
            Box::new(crate::Kind::Variable(variable)),
        )
    );
    assert_eq!(
        scope.lookup("b"),
        Some(crate::Kind::Builtin(psrs_hir::BuiltinType::Symbol))
    );
}

#[test]
fn saturated_aliases_apply_or_discard_their_partial_alias_arguments() {
    for usage in ["Apply (Wrap Int) Boolean", "Ignore (Wrap Int)"] {
        check_ok(&format!(
            "module Main where\ntype Apply f x = f x\ntype Ignore f = Int\ntype Wrap a b = {{ first :: a, second :: b }}\nvalue :: {usage}\nvalue = value\n"
        ));
    }
}

#[test]
fn applying_an_open_row_alias_normalizes_before_saturation() {
    check_ok(
        "module Main where\ntype Apply f x = f x\ntype STATE s r = (state :: Array s | r)\nvalue :: Record (Apply (STATE Int) ())\nvalue = value\n",
    );
}

#[test]
fn repeated_higher_order_alias_application_is_not_a_declaration_cycle() {
    check_ok(
        "module Main where\ntype Apply f x = f x\ntype Wrap a b = { first :: a, second :: b }\nvalue :: Apply (Apply (Wrap Int)) Boolean\nvalue = value\n",
    );
}

#[test]
fn a_remaining_partial_alias_under_a_data_constructor_is_rejected() {
    let errors = check(
        "module Main where\ndata Holder f = Holder (f Boolean)\ntype Wrap a b = { first :: a, second :: b }\nvalue :: Holder (Wrap Int)\nvalue = value\n",
    );
    assert!(
        codes(&errors).contains(&"PartiallyAppliedSynonym"),
        "{errors:?}"
    );
}

#[test]
fn module_rechecks_retain_imported_alias_templates_and_arity() {
    let modules = resolve_program(&[
        (
            "Alias.purs",
            "module Alias where\ntype Apply f x = f x\ntype Wrap a b = { first :: a, second :: b }\n",
        ),
        (
            "Main.purs",
            "module Main where\nimport Alias (Apply, Wrap)\nvalue :: Apply (Wrap Int) Boolean\nvalue = value\n",
        ),
    ]);
    let (environment, errors) = check_env(&modules);
    assert!(errors.is_empty(), "{errors:?}");
    let errors = crate::check_module(&modules[1], &environment);
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn discarded_alias_arguments_still_satisfy_declared_kinds() {
    let errors = check(
        "module Main where\ntype Ignore :: Type -> Type\ntype Ignore a = Int\nvalue :: Ignore Array\nvalue = value\n",
    );
    assert!(codes(&errors).contains(&"KindsDoNotUnify"), "{errors:?}");
}
