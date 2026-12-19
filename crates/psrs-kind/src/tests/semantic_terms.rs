use crate::{
    Kind, KindConstraint, KindState, KindedType, KindedUnificationError, substitute, type_kind,
    visit_free_variables,
};
use psrs_hir::{BuiltinType, ModuleId, TypeId};
use psrs_span::{SourceId, TextRange};
use std::collections::HashMap;

fn named(index: u32) -> Kind {
    Kind::Named(TypeId::new(ModuleId(0), index))
}

fn quantified(state: &mut KindState, sort: Kind, body: impl FnOnce(u32) -> Kind) -> Kind {
    let Kind::Variable(variable) = state.fresh() else {
        unreachable!()
    };
    state.make_rigid(variable);
    Kind::ForAll {
        variable,
        visible: false,
        kind: Box::new(sort),
        body: Box::new(body(variable)),
    }
}

#[test]
fn a_dependent_result_substitutes_the_argument_value_not_its_sort() {
    let mut state = KindState::default();
    let kind = quantified(&mut state, type_kind(), |variable| {
        Kind::Function(
            Box::new(Kind::Variable(variable)),
            Box::new(Kind::Variable(variable)),
        )
    });
    let function = KindedType { ty: named(0), kind };
    let argument = KindedType {
        ty: Kind::Builtin(BuiltinType::Symbol),
        kind: type_kind(),
    };
    let applied = state
        .apply_kind_argument(&function, &argument, TextRange::new(0, 1))
        .unwrap();
    assert_eq!(
        applied.kind,
        Kind::Function(Box::new(argument.ty.clone()), Box::new(argument.ty.clone()))
    );
    assert_eq!(
        applied.ty,
        Kind::KindApplication(Box::new(function.ty), Box::new(argument.ty))
    );
}

#[test]
fn unused_per_use_arguments_survive_and_are_ordinary_unification_variables() {
    let mut state = KindState::default();
    let kind = quantified(&mut state, Kind::Builtin(BuiltinType::Symbol), |_| {
        type_kind()
    });
    let function = KindedType { ty: named(0), kind };
    let first = state
        .instantiate_kind_arguments(function.clone(), TextRange::new(0, 1))
        .unwrap();
    let second = state
        .instantiate_kind_arguments(function, TextRange::new(0, 1))
        .unwrap();
    assert_eq!(first.arguments.len(), 1);
    assert_eq!(first.ty.kind, type_kind());
    assert_ne!(first.ty.ty, second.ty.ty);
    let mut free = Vec::new();
    visit_free_variables(&first.ty.ty, |id| free.push(id));
    assert_eq!(free.len(), 1);
    assert_eq!(Kind::Variable(free[0]), first.arguments[0].ty);
    state
        .unify_kinded(&first.ty, &second.ty, TextRange::new(0, 1))
        .unwrap();
    assert_eq!(
        state.resolve(first.arguments[0].ty.clone()),
        state.resolve(second.arguments[0].ty.clone())
    );
}

#[test]
fn later_argument_sorts_depend_on_earlier_values_in_the_same_graph() {
    let mut state = KindState::default();
    let outer = state.fresh();
    let Kind::Variable(k) = outer else {
        unreachable!()
    };
    state.make_rigid(k);
    let inner = quantified(&mut state, outer, |_| type_kind());
    let function = KindedType {
        ty: named(0),
        kind: Kind::ForAll {
            variable: k,
            visible: false,
            kind: Box::new(type_kind()),
            body: Box::new(inner),
        },
    };
    let instance = state
        .instantiate_kind_arguments(function, TextRange::new(0, 1))
        .unwrap();
    assert_eq!(instance.arguments.len(), 2);
    assert_eq!(instance.arguments[1].kind, instance.arguments[0].ty);
    state
        .unify(
            instance.arguments[0].ty.clone(),
            Kind::Builtin(BuiltinType::Symbol),
            TextRange::new(0, 1),
        )
        .unwrap();
    assert_eq!(
        state.resolve(instance.arguments[1].kind.clone()),
        Kind::Builtin(BuiltinType::Symbol)
    );
    let closed = state.close_kinds(&[instance.ty.ty, instance.arguments[1].ty.clone()]);
    let reopened = KindState::default().instantiate_closed_kinds(&closed);
    let Kind::KindApplication(_, argument) = &reopened[0] else {
        unreachable!()
    };
    assert_eq!(**argument, reopened[1]);
}

#[test]
fn qualified_arguments_keep_nested_visibility_predicates_and_source_ranges() {
    let mut state = KindState::default();
    let argument_kind = quantified(&mut state, type_kind(), |id| Kind::Constrained {
        constraints: vec![KindConstraint {
            kind_arguments: Vec::new(),
            class_id: TypeId::new(ModuleId(2), 3),
            arguments: vec![Kind::Variable(id)],
            span: TextRange::new(20, 30).in_source(SourceId(7)),
        }],
        body: Box::new(Kind::Variable(id)),
    });
    let Kind::ForAll {
        variable,
        kind,
        body,
        ..
    } = argument_kind
    else {
        unreachable!()
    };
    let argument = KindedType {
        ty: Kind::ForAll {
            variable,
            visible: true,
            kind,
            body,
        },
        kind: type_kind(),
    };
    let function = KindedType {
        ty: named(0),
        kind: quantified(&mut state, type_kind(), |_| type_kind()),
    };
    let applied = state
        .apply_kind_argument(&function, &argument, TextRange::new(0, 1))
        .unwrap();
    let closed = state.close_kinds(&[applied.ty]);
    let mut consumer = KindState::default();
    let opened = consumer.instantiate_closed_kinds(&closed);
    let Kind::KindApplication(_, argument) = &opened[0] else {
        unreachable!()
    };
    let Kind::ForAll {
        variable,
        visible,
        body,
        ..
    } = &**argument
    else {
        unreachable!()
    };
    assert!(*visible);
    let Kind::Constrained { constraints, body } = &**body else {
        unreachable!()
    };
    assert_eq!(constraints[0].arguments, [Kind::Variable(*variable)]);
    assert_eq!(
        constraints[0].span,
        TextRange::new(20, 30).in_source(SourceId(7))
    );
    assert_eq!(**body, Kind::Variable(*variable));
    let second = consumer.instantiate_closed_kinds(&closed);
    assert_ne!(opened, second);
    consumer
        .unify(opened[0].clone(), second[0].clone(), TextRange::new(0, 1))
        .unwrap();
}

#[test]
fn kind_application_is_distinct_from_ordinary_application_and_keeps_exact_indices() {
    let mut state = KindState::default();
    let function = KindedType {
        ty: named(0),
        kind: quantified(&mut state, Kind::Builtin(BuiltinType::Int), |_| type_kind()),
    };
    let index =
        Kind::IntegerLiteral(psrs_span::IntegerLiteral::parse("18446744073709551616").unwrap());
    let argument = KindedType {
        ty: index.clone(),
        kind: Kind::Builtin(BuiltinType::Int),
    };
    let applied = state
        .apply_kind_argument(&function, &argument, TextRange::new(0, 1))
        .unwrap();
    assert!(
        state
            .unify(
                applied.ty.clone(),
                Kind::app(named(0), index),
                TextRange::new(0, 1)
            )
            .is_err()
    );
    assert_eq!(substitute(&applied.ty, &HashMap::new()), applied.ty);
}

#[test]
fn failed_kind_argument_checks_restore_partial_sort_equations() {
    let mut state = KindState::default();
    let sort_parameter = state.fresh();
    let expected = Kind::Function(
        Box::new(sort_parameter.clone()),
        Box::new(Kind::Builtin(BuiltinType::Int)),
    );
    let function = KindedType {
        ty: named(0),
        kind: quantified(&mut state, expected, |_| type_kind()),
    };
    let argument = KindedType {
        ty: named(1),
        kind: Kind::Function(
            Box::new(Kind::Builtin(BuiltinType::Symbol)),
            Box::new(Kind::Builtin(BuiltinType::Boolean)),
        ),
    };
    let next = state.peek_next();
    let span = TextRange::new(10, 15).in_source(SourceId(9));
    let error = state
        .apply_kind_argument(&function, &argument, span)
        .unwrap_err();
    assert_eq!(error.code, crate::KINDS_DO_NOT_UNIFY);
    assert_eq!(error.span, span);
    assert_eq!(state.resolve(sort_parameter.clone()), sort_parameter);
    assert_eq!(state.peek_next(), next);
    let malformed = KindedType {
        ty: named(0),
        kind: type_kind(),
    };
    let error = state
        .apply_kind_argument(&malformed, &argument, span)
        .unwrap_err();
    assert_eq!(error.code, "InvalidHir");
    assert_eq!(error.span, span);
}

#[test]
fn value_equation_failures_keep_their_origin_and_roll_back_kind_equations() {
    let mut state = KindState::default();
    let variable = state.fresh();
    let sort = state.fresh();
    let left = KindedType {
        ty: variable.clone(),
        kind: sort.clone(),
    };
    let right = KindedType {
        ty: Kind::KindApplication(Box::new(named(0)), Box::new(variable.clone())),
        kind: type_kind(),
    };
    let error = state
        .unify_kinded(&left, &right, TextRange::new(0, 1))
        .unwrap_err();
    assert!(matches!(error, KindedUnificationError::Value(_)));
    assert_eq!(state.resolve(variable.clone()), variable);
    assert_eq!(state.resolve(sort.clone()), sort);
    let left = KindedType {
        ty: named(0),
        kind: Kind::Builtin(BuiltinType::Symbol),
    };
    let right = KindedType {
        ty: named(0),
        kind: Kind::Builtin(BuiltinType::Int),
    };
    assert!(matches!(
        state.unify_kinded(&left, &right, TextRange::new(0, 1)),
        Err(KindedUnificationError::Kind(_))
    ));
}

#[test]
fn qualified_equations_share_argument_solutions_with_the_body() {
    let mut state = KindState::default();
    let parameter = state.fresh();
    let qualified = |argument: Kind, span| KindedType {
        ty: Kind::Constrained {
            constraints: vec![KindConstraint {
                kind_arguments: Vec::new(),
                class_id: TypeId::new(ModuleId(0), 1),
                arguments: vec![argument.clone()],
                span,
            }],
            body: Box::new(Kind::KindApplication(
                Box::new(named(0)),
                Box::new(argument),
            )),
        },
        kind: type_kind(),
    };
    let left = qualified(parameter.clone(), TextRange::new(1, 2));
    let right = qualified(Kind::SymbolLiteral("foo".into()), TextRange::new(8, 9));
    state
        .unify_kinded(&left, &right, TextRange::new(0, 1))
        .unwrap();
    assert_eq!(
        state.resolve(left.ty),
        qualified(Kind::SymbolLiteral("foo".into()), TextRange::new(1, 2)).ty
    );
    assert_eq!(state.resolve(parameter), Kind::SymbolLiteral("foo".into()));
    let template = state.fresh();
    let source = qualified(
        Kind::KindApplication(Box::new(named(0)), Box::new(template.clone())),
        TextRange::new(2, 3),
    );
    let replaced = substitute(
        &source.ty,
        &HashMap::from([(
            match template {
                Kind::Variable(id) => id,
                _ => unreachable!(),
            },
            Kind::SymbolLiteral("bar".into()),
        )]),
    );
    let expected = qualified(
        Kind::KindApplication(
            Box::new(named(0)),
            Box::new(Kind::SymbolLiteral("bar".into())),
        ),
        TextRange::new(2, 3),
    );
    assert_eq!(replaced, expected.ty);
}

#[test]
fn predicate_shape_and_missing_quantification_fail_without_losing_the_cause() {
    let mut state = KindState::default();
    let parameter = state.fresh();
    let qualified = |class_id, arguments| KindedType {
        ty: Kind::Constrained {
            constraints: vec![KindConstraint {
                kind_arguments: Vec::new(),
                class_id,
                arguments,
                span: TextRange::new(1, 2),
            }],
            body: Box::new(type_kind()),
        },
        kind: type_kind(),
    };
    let class = TypeId::new(ModuleId(0), 1);
    let left = qualified(class, vec![parameter.clone()]);
    for right in [
        qualified(class, vec![]),
        qualified(TypeId::new(ModuleId(0), 2), vec![parameter.clone()]),
    ] {
        assert!(matches!(
            state.unify_kinded(&left, &right, TextRange::new(0, 1)),
            Err(KindedUnificationError::Value(_))
        ));
    }
    let Kind::Variable(id) = parameter else {
        unreachable!()
    };
    let next = state.peek_next();
    assert_eq!(
        state.instantiate_scheme(&crate::KindScheme::monomorphic(left.ty)),
        Err(crate::UnquantifiedKindVariable(id))
    );
    assert_eq!(state.peek_next(), next);
}
