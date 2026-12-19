use super::{check_env, resolve_program};
use crate::{Kind, KindBinder, KindScheme, KindState, type_kind};
use psrs_hir::{BuiltinType, ModuleId, TypeId};
use psrs_span::TextRange;
use std::collections::HashMap;

fn variable(kind: &Kind) -> u32 {
    match kind {
        Kind::Variable(id) => *id,
        _ => panic!("expected variable: {kind:?}"),
    }
}

#[test]
fn typed_allocations_keep_their_supplied_kind_and_missing_metadata_stays_missing() {
    let mut state = KindState::default();
    let symbol = state.fresh_with_kind(Kind::Builtin(BuiltinType::Symbol));
    let algebraic = state.fresh();
    assert_eq!(
        state.variable_kind(variable(&symbol)),
        Some(Kind::Builtin(BuiltinType::Symbol))
    );
    assert_eq!(state.variable_kind(variable(&algebraic)), None);
    let closed = state.close_kinds(&[symbol, algebraic]);
    let mut consumer = KindState::default();
    let opened = consumer.instantiate_closed_kinds(&closed);
    assert_eq!(
        consumer.variable_kind(variable(&opened[0])),
        Some(Kind::Builtin(BuiltinType::Symbol))
    );
    assert_eq!(consumer.variable_kind(variable(&opened[1])), None);
}

#[test]
fn closure_retains_variables_that_occur_only_in_recorded_kinds() {
    let mut producer = KindState::default();
    let sort = producer.fresh_with_kind(type_kind());
    let value = producer.fresh_with_kind(sort);
    let closed = producer.close_kinds(&[value]);
    let mut consumer = KindState::default();
    let first = consumer.instantiate_closed_kinds(&closed);
    let second = consumer.instantiate_closed_kinds(&closed);
    let first_sort = consumer.variable_kind(variable(&first[0])).unwrap();
    let second_sort = consumer.variable_kind(variable(&second[0])).unwrap();
    assert_eq!(
        consumer.variable_kind(variable(&first_sort)),
        Some(type_kind())
    );
    assert_ne!(first_sort, second_sort);
    consumer
        .unify(
            first_sort,
            Kind::Builtin(BuiltinType::Symbol),
            TextRange::new(0, 1),
        )
        .unwrap();
    assert_eq!(
        consumer.variable_kind(variable(&first[0])),
        Some(Kind::Builtin(BuiltinType::Symbol))
    );
    assert_eq!(
        consumer.variable_kind(variable(&second[0])),
        Some(second_sort)
    );
}

#[test]
fn solver_metadata_is_outside_equal_numbered_lexical_binders() {
    let mut producer = KindState::default();
    let global = producer.fresh_with_kind(Kind::Builtin(BuiltinType::Symbol));
    let value = producer.fresh_with_kind(global.clone());
    let kind = Kind::ForAll {
        variable: variable(&global),
        visible: false,
        kind: Box::new(type_kind()),
        body: Box::new(value),
    };
    let closed = producer.close_kinds(&[kind]);
    let mut consumer = KindState::default();
    let opened = consumer.instantiate_closed_kinds(&closed);
    let Kind::ForAll {
        variable: bound,
        body,
        ..
    } = &opened[0]
    else {
        unreachable!()
    };
    let global = consumer.variable_kind(variable(body)).unwrap();
    assert_ne!(global, Kind::Variable(*bound));
    assert_eq!(
        consumer.variable_kind(variable(&global)),
        Some(Kind::Builtin(BuiltinType::Symbol))
    );
    assert_eq!(consumer.variable_kind(*bound), Some(type_kind()));
}

#[test]
fn shared_freshening_retains_sort_dependencies_and_does_not_prescribe_type() {
    let mut state = KindState::default();
    let sort = state.fresh_with_kind(type_kind());
    let value = state.fresh_with_kind(sort.clone());
    let mut mapping = HashMap::new();
    let first = state.freshen_kind_variables(value.clone(), &mut mapping);
    let fresh_sort = state.freshen_kind_variables(sort, &mut mapping);
    assert_eq!(
        state.variable_kind(variable(&first)),
        Some(fresh_sort.clone())
    );
    assert_eq!(state.freshen_kind_variables(value, &mut mapping), first);
    state
        .unify(
            fresh_sort,
            Kind::Builtin(BuiltinType::Symbol),
            TextRange::new(0, 1),
        )
        .unwrap();
    let copied = state.freshen_kind_variables(first, &mut HashMap::new());
    assert_eq!(
        state.variable_kind(variable(&copied)),
        Some(Kind::Builtin(BuiltinType::Symbol))
    );
}

#[test]
fn inferred_constructor_schemas_publish_a_kind_for_every_parameter() {
    let modules = resolve_program(&[("Main.purs", "module Main where\ndata Proxy a = Proxy\n")]);
    let (environment, errors) = check_env(&modules);
    assert!(errors.is_empty(), "{errors:?}");
    let scheme = environment.kind_scheme(modules[0].types[0].id).unwrap();
    assert!(!scheme.variables.is_empty());
    for id in &scheme.variables {
        let binder = scheme
            .binders
            .iter()
            .find(|binder| binder.variable == *id)
            .unwrap();
        assert_eq!(binder.kind, type_kind());
    }
    let mut consumer = KindState::default();
    let instance = consumer.instantiate_scheme(scheme).unwrap();
    assert!(
        instance
            .variables
            .iter()
            .all(|id| consumer.variable_kind(*id).is_some())
    );
}

#[test]
fn imported_symbol_parameters_keep_their_kind_when_freshened_again() {
    let scheme = KindScheme {
        variables: vec![1],
        binders: vec![KindBinder {
            variable: 1,
            kind: Kind::Builtin(BuiltinType::Symbol),
        }],
        kind: Kind::app(Kind::Named(TypeId::new(ModuleId(0), 0)), Kind::Variable(1)),
    };
    let mut consumer = KindState::default();
    let instance = consumer.instantiate_scheme(&scheme).unwrap();
    let copied = consumer.freshen_kind_variables(instance.kind, &mut HashMap::new());
    let Kind::App(_, argument) = copied else {
        unreachable!()
    };
    assert_eq!(
        consumer.variable_kind(variable(&argument)),
        Some(Kind::Builtin(BuiltinType::Symbol))
    );
}
