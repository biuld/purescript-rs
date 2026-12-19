use super::*;

#[test]
fn an_ill_sorted_checked_constructor_retains_its_context_origin() {
    let mut env = CheckedKindEnv::default();
    env.kinds.insert(
        nominal(0),
        KindScheme::monomorphic(Kind::Function(
            Box::new(Kind::SymbolLiteral("not-a-kind".into())),
            Box::new(type_kind()),
        )),
    );
    let mut state = KindState::default();
    let before = state.clone();
    let error = state
        .validate_kinded(&pair(Kind::Named(nominal(0)), type_kind()), &env, SPAN)
        .unwrap_err();
    assert!(matches!(error, SemanticKindError::InvalidContext(_)));
    assert_eq!(error.cause().code, "KindsDoNotUnify");
    assert_eq!(error.official_error_code(), None);
    assert_eq!(state, before);
}

#[test]
fn checking_detects_existing_bindings_that_violate_their_metadata() {
    let mut state = KindState::default();
    let value = state.fresh_with_kind(builtin(BuiltinType::Symbol));
    state.unify(value, type_kind(), SPAN).unwrap();
    let before = state.clone();
    assert!(
        state
            .validate_kinded(
                &pair(builtin(BuiltinType::Int), type_kind()),
                &CheckedKindEnv::default(),
                SPAN
            )
            .is_err()
    );
    assert_eq!(state, before);
}

#[test]
fn missing_and_cyclic_variable_kind_metadata_are_context_errors() {
    let mut state = KindState::default();
    let bare = state.fresh();
    let before = state.clone();
    assert!(matches!(
        state.validate_kinded(&pair(bare, type_kind()), &CheckedKindEnv::default(), SPAN),
        Err(SemanticKindError::InvalidContext(_))
    ));
    assert_eq!(state, before);
    let mut state = KindState::default();
    let a = state.fresh_with_kind(Kind::Variable(1));
    state.fresh_with_kind(Kind::Variable(0));
    let before = state.clone();
    let error = state
        .validate_kinded(&pair(a, type_kind()), &CheckedKindEnv::default(), SPAN)
        .unwrap_err();
    assert_eq!(error.cause().message, "cyclic variable-kind metadata");
    assert_eq!(state, before);
}

#[test]
fn named_schemes_use_complete_lexical_metadata_in_the_consumer_namespace() {
    let mut state = KindState::default();
    let old = state.fresh_with_kind(type_kind());
    state
        .unify(old.clone(), builtin(BuiltinType::Int), SPAN)
        .unwrap();
    let term = Kind::app(
        kind_app(Kind::Named(nominal(0)), builtin(BuiltinType::Symbol)),
        Kind::SymbolLiteral("foo".into()),
    );
    state
        .validate_kinded(&pair(term, type_kind()), &environment(), SPAN)
        .unwrap();
    assert_eq!(state.resolve(old), builtin(BuiltinType::Int));
    let mut env = environment();
    env.kinds.get_mut(&nominal(0)).unwrap().binders.clear();
    let before = state.clone();
    assert!(matches!(
        state.validate_kinded(&pair(Kind::Named(nominal(0)), type_kind()), &env, SPAN),
        Err(SemanticKindError::InvalidContext(_))
    ));
    assert_eq!(state, before);
}

#[test]
fn missing_constructor_and_cyclic_constructor_metadata_do_not_become_type() {
    let mut state = KindState::default();
    let before = state.clone();
    assert!(matches!(
        state.validate_kinded(
            &pair(Kind::Named(nominal(8)), type_kind()),
            &environment(),
            SPAN
        ),
        Err(SemanticKindError::InvalidContext(_))
    ));
    assert_eq!(state, before);
    let mut env = CheckedKindEnv::default();
    env.kinds
        .insert(nominal(8), KindScheme::monomorphic(Kind::Named(nominal(8))));
    let error = state
        .validate_kinded(&pair(Kind::Named(nominal(8)), type_kind()), &env, SPAN)
        .unwrap_err();
    assert_eq!(error.cause().message, "cyclic constructor-kind metadata");
    assert_eq!(state, before);
}

#[test]
fn semantic_input_rejects_aliases_before_nominal_comparison() {
    let modules =
        crate::tests::resolve_program(&[("Main.purs", "module Main where\ntype Alias = Int\n")]);
    let (env, errors) = crate::tests::check_env(&modules);
    assert!(errors.is_empty(), "{errors:?}");
    let mut state = KindState::default();
    let before = state.clone();
    let error = state
        .validate_kinded(
            &pair(Kind::Named(modules[0].types[0].id), type_kind()),
            &env,
            SPAN,
        )
        .unwrap_err();
    assert_eq!(
        error.cause().message,
        "semantic type contains an unexpanded synonym"
    );
    assert_eq!(state, before);
}

#[test]
fn an_expired_alias_cannot_be_laundered_by_resolving_a_parent_term() {
    let mut state = KindState::default();
    let scope = state.begin_scope();
    let local = state.fresh_with_kind(type_kind());
    state
        .unify(local.clone(), builtin(BuiltinType::Int), SPAN)
        .unwrap();
    state.finish_scope(scope, &[], SPAN).unwrap();
    let before = state.clone();
    let term = pair(
        Kind::Function(Box::new(local), Box::new(builtin(BuiltinType::Int))),
        type_kind(),
    );
    assert!(matches!(
        state.validate_kinded(&term, &environment(), SPAN),
        Err(SemanticKindError::InvalidContext(_))
    ));
    assert_eq!(state, before);
}
