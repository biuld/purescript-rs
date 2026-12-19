use super::*;

#[test]
fn qualified_types_share_kind_arguments_values_and_binding_sorts() {
    let mut state = KindState::default();
    let kind = state.fresh_with_kind(type_kind());
    let value = state.fresh_with_kind(kind.clone());
    let left = qualified(kind.clone(), value.clone());
    let right = qualified(
        builtin(BuiltinType::Symbol),
        Kind::SymbolLiteral("foo".into()),
    );
    state
        .unify_checked_kinded(&left, &right, &environment(), SPAN)
        .unwrap();
    assert_eq!(state.resolve(kind), builtin(BuiltinType::Symbol));
    assert_eq!(state.resolve(value), Kind::SymbolLiteral("foo".into()));
}

#[test]
fn predicates_keep_kind_arguments_even_when_the_class_body_ignores_them() {
    let mut env = CheckedKindEnv::default();
    env.kinds.insert(
        nominal(1),
        KindScheme {
            variables: vec![0],
            binders: vec![KindBinder {
                variable: 0,
                kind: type_kind(),
            }],
            kind: crate::constraint_kind(),
        },
    );
    let constrained = |kind_argument| {
        pair(
            Kind::Constrained {
                constraints: vec![KindConstraint {
                    class_id: nominal(1),
                    kind_arguments: vec![kind_argument],
                    arguments: vec![],
                    span: SPAN,
                }],
                body: Box::new(builtin(BuiltinType::Int)),
            },
            type_kind(),
        )
    };
    let mut state = KindState::default();
    let before = state.clone();
    assert!(matches!(
        state.unify_checked_kinded(
            &constrained(builtin(BuiltinType::Int)),
            &constrained(builtin(BuiltinType::Symbol)),
            &env,
            SPAN
        ),
        Err(KindedUnificationError::Value(_))
    ));
    assert_eq!(state, before);
    let free = state.fresh_with_kind(type_kind());
    let closed = state.close_kinds(&[constrained(free).ty]);
    let opened = state.instantiate_closed_kinds(&closed);
    let Kind::Constrained { constraints, .. } = &opened[0] else {
        panic!("qualified type")
    };
    assert_eq!(constraints[0].kind_arguments.len(), 1);
    assert_eq!(constraints[0].all_arguments().count(), 1);
}

#[test]
fn predicate_failures_keep_the_constraint_source_range_and_roll_back() {
    let mut state = KindState::default();
    let source = SPAN.in_source(SourceId(4));
    let bad = qualified(builtin(BuiltinType::Symbol), builtin(BuiltinType::Int));
    let before = state.clone();
    let error = state
        .validate_kinded(&bad, &environment(), SPAN)
        .unwrap_err();
    assert_eq!(error.cause().span, source);
    assert_eq!(state, before);
}

#[test]
fn kind_arguments_can_be_quantified_and_qualified_types_with_scoped_metadata() {
    let mut state = KindState::default();
    let quantified = forall(
        55,
        type_kind(),
        qualified(type_kind(), Kind::Variable(55)).ty,
    );
    let value = state.fresh_with_kind(quantified.clone());
    let input = pair(
        Kind::app(kind_app(Kind::Named(nominal(0)), quantified), value),
        type_kind(),
    );
    state.validate_kinded(&input, &environment(), SPAN).unwrap();
}
