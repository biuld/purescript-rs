use crate::{Kind, KindState, bind_kind_variable, type_kind};
use psrs_hir::BuiltinType;
use psrs_span::TextRange;

const SPAN: TextRange = TextRange::new(10, 20);

fn variable(kind: Kind) -> u32 {
    let Kind::Variable(id) = kind else {
        panic!("variable expected")
    };
    id
}

fn forall(id: u32, body: Kind) -> Kind {
    Kind::ForAll {
        variable: id,
        visible: false,
        kind: Box::new(type_kind()),
        body: Box::new(body),
    }
}

#[test]
fn direct_bindings_respect_rigidity() {
    let mut state = KindState::default();
    let id = variable(state.fresh());
    state.make_rigid(id);
    assert!(bind_kind_variable(&mut state, id, type_kind(), SPAN).is_err());
    assert_eq!(state.resolve(Kind::Variable(id)), Kind::Variable(id));
}

#[test]
fn direct_bindings_check_the_existing_solution_instead_of_overwriting_it() {
    let mut state = KindState::default();
    let id = variable(state.fresh());
    bind_kind_variable(&mut state, id, type_kind(), SPAN).unwrap();
    assert!(bind_kind_variable(&mut state, id, Kind::Builtin(BuiltinType::Symbol), SPAN).is_err());
    assert_eq!(state.resolve(Kind::Variable(id)), type_kind());
}

#[test]
fn direct_bindings_reject_cycles_through_existing_aliases() {
    let mut state = KindState::default();
    let a = variable(state.fresh());
    let b = variable(state.fresh());
    bind_kind_variable(&mut state, a, Kind::Variable(b), SPAN).unwrap();
    let error = bind_kind_variable(&mut state, b, Kind::row(Kind::Variable(a)), SPAN).unwrap_err();
    assert_eq!(error.code, "InfiniteKind");
    assert_eq!(state.resolve(Kind::Variable(a)), Kind::Variable(b));
}

#[test]
fn lexical_forall_binders_never_read_equal_numbered_solver_solutions() {
    let mut state = KindState::default();
    let id = variable(state.fresh());
    state.unify(Kind::Variable(id), type_kind(), SPAN).unwrap();
    let left = forall(id, Kind::Variable(id));
    let right = forall(77, type_kind());
    assert!(state.unify(left, right, SPAN).is_err());
    assert_eq!(state.resolve(Kind::Variable(id)), type_kind());
}

#[test]
fn forall_comparison_cannot_capture_an_outer_unknown() {
    let mut state = KindState::default();
    let outer = state.fresh();
    assert!(
        state
            .unify(
                forall(77, outer.clone()),
                forall(88, Kind::Variable(88)),
                SPAN
            )
            .is_err()
    );
    assert_eq!(state.resolve(outer.clone()), outer);
}

#[test]
fn successful_forall_equations_can_solve_outer_unknowns_without_capture() {
    let mut state = KindState::default();
    let outer = state.fresh();
    state
        .unify(forall(77, outer.clone()), forall(88, type_kind()), SPAN)
        .unwrap();
    assert_eq!(state.resolve(outer), type_kind());
}

#[test]
fn failed_forall_bodies_roll_back_binder_sort_equations() {
    let mut state = KindState::default();
    let sort = state.fresh();
    let before = state.clone();
    let left = Kind::ForAll {
        variable: 77,
        visible: false,
        kind: Box::new(sort),
        body: Box::new(Kind::Variable(77)),
    };
    assert!(state.unify(left, forall(88, type_kind()), SPAN).is_err());
    assert_eq!(state, before);
}

#[test]
fn direct_self_bindings_are_identity_equations() {
    let mut state = KindState::default();
    let id = variable(state.fresh());
    let before = state.clone();
    bind_kind_variable(&mut state, id, Kind::Variable(id), SPAN).unwrap();
    assert_eq!(state, before);
}

#[test]
fn unowned_free_variables_are_errors_instead_of_consumer_cells() {
    let mut state = KindState::default();
    let before = state.clone();
    let error = state
        .unify(Kind::Variable(900), type_kind(), SPAN)
        .unwrap_err();
    assert_eq!(error.code, "InvalidHir");
    assert_eq!(error.span, SPAN);
    assert_eq!(state, before);
}

#[test]
fn failed_quantified_denotation_restores_all_solver_state_and_lexical_bindings() {
    use crate::{CheckedKindEnv, KindScope, denote_kind};
    use psrs_hir::{Type, TypeKind, TypeParameter};
    let mut state = KindState::default();
    let before = state.clone();
    let annotation = Type {
        span: SPAN,
        kind: TypeKind::Forall {
            variables: vec![TypeParameter {
                name: "local".into(),
                name_span: SPAN,
                visible: false,
                kind: None,
            }],
            body: Box::new(Type {
                span: SPAN,
                kind: TypeKind::Integer("not-an-integer".into()),
            }),
        },
    };
    let mut scope = KindScope::new(&mut state);
    scope.bind("outer".into(), type_kind());
    let error = denote_kind(&annotation, &mut scope, &CheckedKindEnv::default()).unwrap_err();
    assert_eq!(error.code, "InvalidHir");
    assert_eq!(scope.lookup("outer"), Some(type_kind()));
    assert_eq!(scope.lookup("local"), None);
    assert_eq!(*scope.state(), before);
}
