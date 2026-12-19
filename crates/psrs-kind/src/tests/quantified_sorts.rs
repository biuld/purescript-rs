use crate::{
    CheckedKindEnv, Kind, KindScope, KindState, denote_kind, occurs, substitute, type_kind,
};
use psrs_hir::{BuiltinType, Type, TypeKind, TypeParameter};
use psrs_span::TextRange;
use std::collections::HashMap;

fn forall(variable: u32, sort: Kind, body: Kind) -> Kind {
    Kind::ForAll {
        variable,
        visible: false,
        kind: Box::new(sort),
        body: Box::new(body),
    }
}

fn denote(sort: Option<BuiltinType>) -> Kind {
    let span = TextRange::new(10, 20);
    let ty = Type {
        span,
        kind: TypeKind::Forall {
            variables: vec![TypeParameter {
                name: "s".into(),
                name_span: span,
                visible: false,
                kind: sort.map(|sort| Type {
                    span,
                    kind: TypeKind::Constructor(sort),
                }),
            }],
            body: Box::new(Type {
                span,
                kind: TypeKind::Constructor(BuiltinType::Type),
            }),
        },
    };
    let mut state = KindState::default();
    denote_kind(
        &ty,
        &mut KindScope::new(&mut state),
        &CheckedKindEnv::default(),
    )
    .unwrap()
}

#[test]
fn denotation_preserves_unused_binder_sorts_and_equality_checks_them() {
    let symbol = denote(Some(BuiltinType::Symbol));
    let integer = denote(Some(BuiltinType::Int));
    assert_ne!(symbol, integer);
    let mut state = KindState::starting_at(10);
    assert!(
        state
            .unify(symbol.clone(), symbol, TextRange::new(0, 1))
            .is_ok()
    );
    let error = state
        .unify(
            denote(Some(BuiltinType::Symbol)),
            integer,
            TextRange::new(0, 1),
        )
        .unwrap_err();
    assert_eq!(error.code, crate::KINDS_DO_NOT_UNIFY);
}

#[test]
fn an_unannotated_binder_retains_a_distinct_inference_sort() {
    let Kind::ForAll { variable, kind, .. } = denote(None) else {
        panic!("quantifier retained")
    };
    let Kind::Variable(sort) = *kind else {
        panic!("the absent annotation does not prescribe Type")
    };
    assert_ne!(variable, sort);
}

#[test]
fn substitution_and_occurs_see_the_sort_outside_the_binders_scope() {
    let kind = forall(7, Kind::Variable(7), Kind::Variable(7));
    assert!(occurs(7, &kind));
    assert_eq!(
        substitute(
            &kind,
            &HashMap::from([(7, Kind::Builtin(BuiltinType::Symbol))])
        ),
        forall(7, Kind::Builtin(BuiltinType::Symbol), Kind::Variable(7))
    );
    assert!(!occurs(7, &forall(7, type_kind(), Kind::Variable(7))));
}

#[test]
fn resolution_preserves_the_lexical_body_and_resolves_the_outer_sort() {
    let mut state = KindState::default();
    let Kind::Variable(variable) = state.fresh() else {
        unreachable!()
    };
    state
        .unify(
            Kind::Variable(variable),
            Kind::Builtin(BuiltinType::Symbol),
            TextRange::new(0, 1),
        )
        .unwrap();
    assert_eq!(
        state.resolve(forall(
            variable,
            Kind::Variable(variable),
            Kind::Variable(variable)
        )),
        forall(
            variable,
            Kind::Builtin(BuiltinType::Symbol),
            Kind::Variable(variable)
        )
    );
}

#[test]
fn closed_interfaces_retain_parameters_mentioned_only_in_binder_sorts() {
    let mut producer = KindState::default();
    let free = producer.fresh();
    let closed = producer.close_kinds(&[forall(100, free.clone(), type_kind()), free]);
    let mut consumer = KindState::default();
    let first = consumer.instantiate_closed_kinds(&closed);
    let second = consumer.instantiate_closed_kinds(&closed);
    let Kind::ForAll {
        kind: first_sort, ..
    } = &first[0]
    else {
        unreachable!()
    };
    let Kind::ForAll {
        kind: second_sort, ..
    } = &second[0]
    else {
        unreachable!()
    };
    assert_eq!(**first_sort, first[1]);
    assert_eq!(**second_sort, second[1]);
    assert_ne!(first[1], second[1]);
}

#[test]
fn closing_dependent_binder_sorts_preserves_outer_lexical_identities() {
    let kind = forall(
        70,
        type_kind(),
        forall(71, Kind::Variable(70), Kind::Variable(71)),
    );
    let closed = KindState::default().close_kinds(&[kind]);
    let mut consumer = KindState::starting_at(100);
    let opened = consumer.instantiate_closed_kinds(&closed);
    let Kind::ForAll {
        variable: outer,
        body,
        ..
    } = &opened[0]
    else {
        unreachable!()
    };
    let Kind::ForAll {
        variable: inner,
        kind,
        body,
        ..
    } = &**body
    else {
        unreachable!()
    };
    assert_eq!(**kind, Kind::Variable(*outer));
    assert_eq!(**body, Kind::Variable(*inner));
    assert!(consumer.is_rigid(*outer) && consumer.is_rigid(*inner));
    assert_ne!(outer, inner);
}
