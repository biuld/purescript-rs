use super::*;

const SPAN: TextRange = TextRange::new(3, 9);

fn id(kind: &Kind) -> u32 {
    let Kind::Variable(id) = kind else {
        panic!("variable expected")
    };
    *id
}

#[test]
fn promotion_keeps_value_and_sort_dependencies_at_the_outer_level() {
    let mut state = KindState::default();
    let outer = state.fresh();
    let mut captured = None;
    state
        .with_quantified_scope(SPAN, |state| {
            let sort = state.fresh();
            let value = state.fresh_with_kind(sort.clone());
            state.unify(outer.clone(), Kind::row(value.clone()), SPAN)?;
            assert_eq!(state.levels[&id(&value)], 0);
            assert_eq!(state.levels[&id(&sort)], 0);
            captured = Some((sort, value));
            Ok(())
        })
        .unwrap();
    let (sort, value) = captured.unwrap();
    let before = state.clone();
    assert!(
        state
            .with_quantified_scope(SPAN, |state| {
                let skolem = state.fresh();
                state.make_rigid(id(&skolem));
                state.unify(sort, skolem, SPAN)
            })
            .is_err()
    );
    assert_eq!(state, before);
    assert_eq!(state.resolve(outer), Kind::row(value));
}

#[test]
fn escape_through_a_sort_rolls_back_every_planned_promotion() {
    let mut state = KindState::default();
    let outer = state.fresh();
    state
        .with_quantified_scope(SPAN, |state| {
            let plain = state.fresh();
            let skolem = state.fresh();
            state.make_rigid(id(&skolem));
            let dependent = state.fresh_with_kind(skolem);
            let before = state.clone();
            let error = state
                .unify(outer.clone(), Kind::app(plain, dependent), SPAN)
                .unwrap_err();
            assert_eq!(
                error.message,
                "a quantified kind variable would escape its scope"
            );
            assert_eq!(*state, before);
            Ok(())
        })
        .unwrap();
    assert_eq!(state.resolve(outer.clone()), outer);
}

#[test]
fn scope_failure_restores_equations_metadata_rigidity_levels_and_allocations() {
    let mut state = KindState::default();
    let outer = state.fresh();
    let before = state.clone();
    assert!(
        state
            .with_quantified_scope(SPAN, |state| {
                let local = state.fresh_with_kind(crate::type_kind());
                state.make_rigid(id(&local));
                state.unify(outer.clone(), crate::type_kind(), SPAN)?;
                state.unify(local, crate::type_kind(), SPAN)
            })
            .is_err()
    );
    assert_eq!(state, before);
}

#[test]
fn reserving_scratch_allocations_keeps_new_cell_facts_without_old_equations() {
    let mut state = KindState::default();
    let outer = state.fresh();
    let mut scratch = state.clone();
    let local = scratch.fresh_with_kind(crate::type_kind());
    scratch.make_rigid(id(&local));
    scratch
        .unify(outer.clone(), crate::type_kind(), SPAN)
        .unwrap();
    state.reserve_allocations(&scratch);
    assert_eq!(state.resolve(outer.clone()), outer);
    assert_eq!(state.variable_kind(id(&local)), Some(crate::type_kind()));
    assert!(state.is_rigid(id(&local)));
    assert_eq!(state.levels[&id(&local)], scratch.levels[&id(&local)]);
    assert_eq!(state.peek_next(), scratch.peek_next());
}

#[test]
fn local_rigid_exports_restore_the_whole_entry_state() {
    let mut state = KindState::default();
    let before = state.clone();
    let checkpoint = state.begin_scope();
    let local = state.fresh_with_kind(crate::type_kind());
    state.make_rigid(id(&local));
    assert!(state.finish_scope(checkpoint, &[local], SPAN).is_err());
    assert_eq!(state, before);
}

#[test]
fn flexible_exports_promote_their_sort_dependencies_to_the_parent() {
    let mut state = KindState::default();
    let checkpoint = state.begin_scope();
    let sort = state.fresh();
    let value = state.fresh_with_kind(sort.clone());
    let exports = state
        .finish_scope(checkpoint, std::slice::from_ref(&value), SPAN)
        .unwrap();
    assert_eq!(exports.as_slice(), std::slice::from_ref(&value));
    assert_eq!(state.levels[&id(&value)], 0);
    assert_eq!(state.variable_scopes[&id(&value)], 0);
    assert_eq!(state.levels[&id(&sort)], 0);
    state.unify(sort, crate::type_kind(), SPAN).unwrap();
}

#[test]
fn expired_rigids_cannot_be_used_in_a_sibling_scope_at_the_same_depth() {
    let mut state = KindState::default();
    let checkpoint = state.begin_scope();
    let old = state.fresh();
    state.make_rigid(id(&old));
    state.finish_scope(checkpoint, &[], SPAN).unwrap();
    let checkpoint = state.begin_scope();
    let new = state.fresh();
    let before = state.clone();
    let error = state.unify(new, old, SPAN).unwrap_err();
    assert_eq!(error.code, "InvalidHir");
    assert_eq!(state, before);
    state.abort_scope(checkpoint, SPAN).unwrap();
}

#[test]
fn lexical_forall_exports_close_the_binder_instead_of_exporting_a_free_rigid() {
    let mut state = KindState::default();
    let checkpoint = state.begin_scope();
    let local = state.fresh_with_kind(crate::type_kind());
    state.make_rigid(id(&local));
    let term = Kind::ForAll {
        variable: id(&local),
        visible: false,
        kind: Box::new(crate::type_kind()),
        body: Box::new(local),
    };
    let exports = state
        .finish_scope(checkpoint, std::slice::from_ref(&term), SPAN)
        .unwrap();
    let other = Kind::ForAll {
        variable: 900,
        visible: false,
        kind: Box::new(crate::type_kind()),
        body: Box::new(Kind::Variable(900)),
    };
    state.unify(exports[0].clone(), other, SPAN).unwrap();
}

#[test]
fn misordered_scope_exit_is_an_error_and_restores_the_entry_snapshot() {
    let mut state = KindState::default();
    let before = state.clone();
    let outer = state.begin_scope();
    let _inner = state.begin_scope();
    let error = state.finish_scope(outer, &[], SPAN).unwrap_err();
    assert_eq!(error.code, "InvalidHir");
    assert_eq!(state, before);
}
