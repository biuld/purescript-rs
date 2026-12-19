//! Free value identities, respecting lambda, recursive-let and pattern scopes.
use crate::{Evidence, EvidenceKind, Expr, ExprKind, Pattern, PatternKind};
use psrs_hir::LocalId;
use std::collections::HashSet;

pub fn free_locals(expression: &Expr) -> HashSet<LocalId> {
    let mut result = HashSet::new();
    expression_locals(expression, &HashSet::new(), &mut result);
    result
}

fn expression_locals(expression: &Expr, bound: &HashSet<LocalId>, result: &mut HashSet<LocalId>) {
    psrs_span::with_sufficient_stack(|| match &expression.kind {
        ExprKind::Local(id) => {
            if !bound.contains(id) {
                result.insert(*id);
            }
        }
        ExprKind::Lambda { binder, body } => {
            let mut scope = bound.clone();
            scope.insert(binder.id);
            expression_locals(body, &scope, result);
        }
        ExprKind::Let { bindings, body } => {
            let mut scope = bound.clone();
            scope.extend(bindings.iter().map(|binding| binding.binder.id));
            for binding in bindings {
                expression_locals(&binding.value, &scope, result);
            }
            expression_locals(body, &scope, result);
        }
        ExprKind::Case {
            scrutinee,
            branches,
        } => {
            expression_locals(scrutinee, bound, result);
            for branch in branches {
                let mut scope = bound.clone();
                pattern_binders(&branch.pattern, &mut scope);
                expression_locals(&branch.value, &scope, result);
            }
        }
        ExprKind::Array(values) => values
            .iter()
            .for_each(|value| expression_locals(value, bound, result)),
        ExprKind::Record(fields) => fields
            .iter()
            .for_each(|(_, value)| expression_locals(value, bound, result)),
        ExprKind::RecordUpdate { expression, fields } => {
            expression_locals(expression, bound, result);
            fields
                .iter()
                .for_each(|(_, value)| expression_locals(value, bound, result));
        }
        ExprKind::FieldAccess { expression, .. }
        | ExprKind::UnsafeCoerce {
            value: expression, ..
        } => expression_locals(expression, bound, result),
        ExprKind::Application(function, argument) => {
            expression_locals(function, bound, result);
            expression_locals(argument, bound, result);
        }
        ExprKind::If {
            condition,
            then_branch,
            else_branch,
        } => {
            expression_locals(condition, bound, result);
            expression_locals(then_branch, bound, result);
            expression_locals(else_branch, bound, result);
        }
        ExprKind::Evidence(evidence) => evidence_locals(evidence, bound, result),
        ExprKind::Coerce {
            value, evidence, ..
        } => {
            expression_locals(value, bound, result);
            evidence_locals(evidence, bound, result);
        }
        ExprKind::Global(_)
        | ExprKind::Integer(_)
        | ExprKind::SourceInteger(_)
        | ExprKind::Number(_)
        | ExprKind::Boolean(_)
        | ExprKind::String(_)
        | ExprKind::Char(_)
        | ExprKind::Trap => {}
    });
}

fn evidence_locals(evidence: &Evidence, bound: &HashSet<LocalId>, result: &mut HashSet<LocalId>) {
    psrs_span::with_sufficient_stack(|| match &evidence.kind {
        EvidenceKind::Given(id) => {
            if !bound.contains(id) {
                result.insert(*id);
            }
        }
        EvidenceKind::DictionaryValue(value) => expression_locals(value, bound, result),
        EvidenceKind::Superclass { parent, .. } => evidence_locals(parent, bound, result),
        EvidenceKind::Instance { context, .. } => context
            .iter()
            .for_each(|value| evidence_locals(value, bound, result)),
        EvidenceKind::Global(_)
        | EvidenceKind::Coercible { .. }
        | EvidenceKind::Primitive { .. } => {}
    })
}

pub(crate) fn pattern_binders(pattern: &Pattern, bound: &mut HashSet<LocalId>) {
    psrs_span::with_sufficient_stack(|| match &pattern.kind {
        PatternKind::Var { id, .. } => {
            bound.insert(*id);
        }
        PatternKind::Named { id, pattern } => {
            bound.insert(*id);
            pattern_binders(pattern, bound);
        }
        PatternKind::Constructor { arguments, .. }
        | PatternKind::Array {
            elements: arguments,
        } => arguments
            .iter()
            .for_each(|pattern| pattern_binders(pattern, bound)),
        PatternKind::Record { fields } => fields
            .iter()
            .for_each(|(_, pattern)| pattern_binders(pattern, bound)),
        PatternKind::Wildcard | PatternKind::Literal { .. } => {}
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Binder, TypeId};
    use psrs_span::TextRange;

    fn expression(kind: ExprKind) -> Expr {
        Expr {
            kind,
            ty: TypeId(0),
            span: TextRange::new(0, 1),
        }
    }

    #[test]
    fn captures_are_free_but_lambda_parameters_are_not() {
        let body = expression(ExprKind::Record(vec![
            ("capture".into(), expression(ExprKind::Local(LocalId(0)))),
            ("parameter".into(), expression(ExprKind::Local(LocalId(1)))),
        ]));
        let lambda = expression(ExprKind::Lambda {
            binder: Binder {
                id: LocalId(1),
                name: "argument".into(),
                ty: TypeId(0),
                span: body.span,
            },
            body: Box::new(body),
        });
        assert_eq!(free_locals(&lambda), HashSet::from([LocalId(0)]));
    }

    #[test]
    fn dictionary_uses_participate_in_the_same_lexical_scope() {
        let evidence = expression(ExprKind::Evidence(Evidence {
            kind: EvidenceKind::Given(LocalId(4)),
            class_id: psrs_hir::TypeId::new(psrs_hir::ModuleId(0), 0),
            ty: TypeId(0),
            span: TextRange::new(0, 1),
        }));
        assert_eq!(free_locals(&evidence), HashSet::from([LocalId(4)]));
        let lambda = expression(ExprKind::Lambda {
            binder: Binder {
                id: LocalId(4),
                name: "dictionary".into(),
                ty: TypeId(0),
                span: evidence.span,
            },
            body: Box::new(evidence),
        });
        assert!(free_locals(&lambda).is_empty());
    }
}
