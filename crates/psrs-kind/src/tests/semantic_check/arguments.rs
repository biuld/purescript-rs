use super::*;

#[test]
fn missing_semantic_kind_applications_are_not_guessed_from_the_environment() {
    let mut state = KindState::default();
    let before = state.clone();
    let input = pair(
        Kind::app(Kind::Named(nominal(0)), builtin(BuiltinType::Int)),
        type_kind(),
    );
    let error = state
        .validate_kinded(&input, &environment(), SPAN)
        .unwrap_err();
    assert_eq!(error.cause().code, "InvalidHir");
    assert_eq!(state, before);
}

#[test]
fn checked_instantiation_keeps_unused_arguments_in_the_ordinary_value_graph() {
    let mut env = CheckedKindEnv::default();
    env.kinds.insert(
        nominal(0),
        KindScheme {
            variables: vec![0],
            binders: vec![KindBinder {
                variable: 0,
                kind: builtin(BuiltinType::Symbol),
            }],
            kind: type_kind(),
        },
    );
    let mut state = KindState::default();
    let function = pair(
        Kind::Named(nominal(0)),
        forall(77, builtin(BuiltinType::Symbol), type_kind()),
    );
    let first = state
        .instantiate_checked_kind_arguments(function.clone(), &env, SPAN)
        .unwrap();
    let second = state
        .instantiate_checked_kind_arguments(function, &env, SPAN)
        .unwrap();
    assert_eq!(first.arguments.len(), 1);
    assert_ne!(first.ty.ty, second.ty.ty);
    state
        .unify_checked_kinded(&first.ty, &second.ty, &env, SPAN)
        .unwrap();
    assert_eq!(
        state.resolve(first.arguments[0].ty.clone()),
        state.resolve(second.arguments[0].ty.clone())
    );
}

#[test]
fn checked_kind_application_rejects_a_false_argument_claim_atomically() {
    let mut state = KindState::default();
    let function = pair(
        Kind::Named(nominal(0)),
        forall(
            77,
            type_kind(),
            Kind::Function(Box::new(Kind::Variable(77)), Box::new(type_kind())),
        ),
    );
    let before = state.clone();
    let false_claim = pair(Kind::SymbolLiteral("foo".into()), type_kind());
    assert!(
        state
            .apply_checked_kind_argument(&function, &false_claim, &environment(), SPAN)
            .is_err()
    );
    assert_eq!(state, before);
    let applied = state
        .apply_checked_kind_argument(
            &function,
            &pair(builtin(BuiltinType::Symbol), type_kind()),
            &environment(),
            SPAN,
        )
        .unwrap();
    assert_eq!(
        applied.kind,
        Kind::Function(
            Box::new(builtin(BuiltinType::Symbol)),
            Box::new(type_kind())
        )
    );
}
