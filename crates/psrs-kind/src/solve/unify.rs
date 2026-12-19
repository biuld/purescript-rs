use super::*;

/// Solves the kind equation `left = right`.
///
/// Both sides are resolved through the one substitution first, so a binding
/// made earlier decides what the equation means. A rigid `forall` binder never
/// binds, which is what rejects a kind annotation that would capture one.
pub fn unify_kind(
    state: &mut KindState,
    left: Kind,
    right: Kind,
    span: TextRange,
) -> Result<(), KindError> {
    state.validate_variables(&left, span)?;
    state.validate_variables(&right, span)?;
    let left = state.resolve(left);
    let right = state.resolve(right);
    match (left, right) {
        (Kind::Variable(a), Kind::Variable(b)) if a == b => Ok(()),
        (Kind::Variable(a), Kind::Variable(b)) => match (state.is_rigid(a), state.is_rigid(b)) {
            (true, true) => Err(kinds_do_not_unify(span)),
            (true, false) => state.bind_unbound(b, Kind::Variable(a), span),
            (false, _) => state.bind_unbound(a, Kind::Variable(b), span),
        },
        (Kind::Variable(a), _) if state.is_rigid(a) => Err(kinds_do_not_unify(span)),
        (_, Kind::Variable(b)) if state.is_rigid(b) => Err(kinds_do_not_unify(span)),
        (Kind::Variable(a), other) | (other, Kind::Variable(a)) => {
            state.bind_unbound(a, other, span)
        }
        (Kind::Builtin(a), Kind::Builtin(b)) if a == b => Ok(()),
        (Kind::Named(a), Kind::Named(b)) if a == b => Ok(()),
        (Kind::IntegerLiteral(a), Kind::IntegerLiteral(b)) if a == b => Ok(()),
        (Kind::SymbolLiteral(a), Kind::SymbolLiteral(b)) if a == b => Ok(()),
        (Kind::TypeVariable(left), Kind::TypeVariable(right)) if left == right => Ok(()),
        (Kind::App(f1, a1), Kind::App(f2, a2))
        | (Kind::KindApplication(f1, a1), Kind::KindApplication(f2, a2)) => {
            unify_kind(state, *f1, *f2, span)?;
            unify_kind(state, *a1, *a2, span)
        }
        (Kind::Function(p1, r1), Kind::Function(p2, r2)) => {
            unify_kind(state, *p1, *p2, span)?;
            unify_kind(state, *r1, *r2, span)
        }
        (
            Kind::ForAll {
                variable: left_variable,
                kind: left_kind,
                body: left_body,
                ..
            },
            Kind::ForAll {
                variable: right_variable,
                kind: right_kind,
                body: right_body,
                ..
            },
        ) => state.with_quantified_scope(span, |state| {
            unify_kind(state, (*left_kind).clone(), *right_kind, span)?;
            let skolem = state.fresh_with_kind(state.resolve(*left_kind));
            let Kind::Variable(id) = skolem else {
                unreachable!()
            };
            state.make_rigid(id);
            let left_body = substitute(
                &left_body,
                &HashMap::from([(left_variable, skolem.clone())]),
            );
            let right_body = substitute(&right_body, &HashMap::from([(right_variable, skolem)]));
            unify_kind(state, left_body, right_body, span)
        }),
        (
            Kind::Constrained {
                constraints: left,
                body: left_body,
            },
            Kind::Constrained {
                constraints: right,
                body: right_body,
            },
        ) if left.len() == right.len()
            && left.iter().zip(&right).all(|(a, b)| {
                a.class_id == b.class_id
                    && a.kind_arguments.len() == b.kind_arguments.len()
                    && a.arguments.len() == b.arguments.len()
            }) =>
        {
            for (a, b) in left.into_iter().zip(right) {
                for (a, b) in a.into_all_arguments().zip(b.into_all_arguments()) {
                    unify_kind(state, a, b, span)?;
                }
            }
            unify_kind(state, *left_body, *right_body, span)
        }
        (Kind::RowEmpty, Kind::RowEmpty) => Ok(()),
        (
            Kind::RowExtend {
                label: left_label,
                field: left_field,
                tail: left_tail,
            },
            Kind::RowExtend {
                label: right_label,
                field: right_field,
                tail: right_tail,
            },
        ) if left_label == right_label => {
            unify_kind(state, *left_field, *right_field, span)?;
            unify_kind(state, *left_tail, *right_tail, span)
        }
        _ => Err(kinds_do_not_unify(span)),
    }
}

/// Poses a binding equation through the same owner as ordinary unification.
/// Existing solutions, rigidity, occurrence and scope checks cannot be bypassed.
pub fn bind_kind_variable(
    state: &mut KindState,
    variable: u32,
    kind: Kind,
    span: TextRange,
) -> Result<(), KindError> {
    unify_kind(state, Kind::Variable(variable), kind, span)
}
