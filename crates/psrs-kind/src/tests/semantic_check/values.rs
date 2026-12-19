use super::*;

#[test]
fn checked_equations_reject_a_fabricated_sort_before_binding() {
    let mut state = KindState::default();
    let value = state.fresh_with_kind(builtin(BuiltinType::Symbol));
    let left = pair(value, builtin(BuiltinType::Symbol));
    let right = pair(
        Kind::IntegerLiteral(psrs_span::IntegerLiteral::parse("1").unwrap()),
        builtin(BuiltinType::Symbol),
    );
    let before = state.clone();
    assert!(matches!(
        state.unify_checked_kinded(&left, &right, &CheckedKindEnv::default(), SPAN),
        Err(KindedUnificationError::Input(_))
    ));
    assert_eq!(state, before);
    state.unify_kinded(&left, &right, SPAN).unwrap();
}

#[test]
fn nested_forall_validation_infers_binder_sorts_without_reading_numeric_aliases() {
    let mut state = KindState::default();
    let external = state.fresh_with_kind(type_kind());
    state
        .unify(external.clone(), builtin(BuiltinType::Int), SPAN)
        .unwrap();
    let sort = state.fresh_with_kind(type_kind());
    let term = forall(
        0,
        sort.clone(),
        Kind::Function(Box::new(Kind::Variable(0)), Box::new(Kind::Variable(0))),
    );
    state
        .validate_kinded(&pair(term, type_kind()), &CheckedKindEnv::default(), SPAN)
        .unwrap();
    assert_eq!(state.resolve(sort), type_kind());
    assert_eq!(state.resolve(external), builtin(BuiltinType::Int));
}

#[test]
fn arrows_and_explicit_function_constructor_applications_are_the_same_term() {
    let mut state = KindState::default();
    let parameter = builtin(BuiltinType::Int);
    let left = pair(
        Kind::Function(Box::new(parameter.clone()), Box::new(parameter.clone())),
        type_kind(),
    );
    let right = pair(
        Kind::App(
            Box::new(Kind::App(
                Box::new(builtin(BuiltinType::Function)),
                Box::new(parameter.clone()),
            )),
            Box::new(parameter),
        ),
        type_kind(),
    );
    state
        .unify_checked_kinded(&left, &right, &CheckedKindEnv::default(), SPAN)
        .unwrap();
}

#[test]
fn rows_require_explicit_element_kinds_and_check_every_field() {
    let mut state = KindState::default();
    let tail = kind_app(Kind::RowEmpty, type_kind());
    let row = Kind::RowExtend {
        label: "x".into(),
        field: Box::new(builtin(BuiltinType::Int)),
        tail: Box::new(tail.clone()),
    };
    state
        .validate_kinded(
            &pair(Kind::app(builtin(BuiltinType::Record), row), type_kind()),
            &CheckedKindEnv::default(),
            SPAN,
        )
        .unwrap();
    let bad = Kind::RowExtend {
        label: "x".into(),
        field: Box::new(Kind::SymbolLiteral("wrong".into())),
        tail: Box::new(tail),
    };
    let before = state.clone();
    assert!(
        state
            .validate_kinded(
                &pair(bad, Kind::row(type_kind())),
                &CheckedKindEnv::default(),
                SPAN
            )
            .is_err()
    );
    assert_eq!(state, before);
}

#[test]
fn exact_integer_indices_survive_checked_applications() {
    let mut state = KindState::default();
    let index =
        Kind::IntegerLiteral(psrs_span::IntegerLiteral::parse("18446744073709551616").unwrap());
    let ty = Kind::app(
        kind_app(Kind::Named(nominal(0)), builtin(BuiltinType::Int)),
        index.clone(),
    );
    let input = pair(ty, type_kind());
    state
        .unify_checked_kinded(&input, &input, &environment(), SPAN)
        .unwrap();
    let Kind::App(_, result) = state.resolve(input.ty) else {
        panic!("indexed value")
    };
    assert_eq!(*result, index);
}
