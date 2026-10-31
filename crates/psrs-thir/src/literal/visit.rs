use crate::{Evidence, EvidenceKind, Expr, ExprKind};

pub(super) fn walk(expression: &mut Expr, visitor: &mut impl FnMut(&mut Expr)) {
    psrs_span::with_sufficient_stack(|| {
        visitor(expression);
        children(expression, &mut |child| walk(child, visitor));
    });
}

pub(super) fn children(expression: &mut Expr, visitor: &mut impl FnMut(&mut Expr)) {
    match &mut expression.kind {
        ExprKind::Array(values) => values.iter_mut().for_each(visitor),
        ExprKind::Record(fields) => fields.iter_mut().for_each(|(_, value)| visitor(value)),
        ExprKind::RecordUpdate { expression, fields } => {
            visitor(expression);
            fields.iter_mut().for_each(|(_, value)| visitor(value));
        }
        ExprKind::FieldAccess { expression, .. }
        | ExprKind::UnsafeCoerce {
            value: expression, ..
        }
        | ExprKind::Lambda {
            body: expression, ..
        } => visitor(expression),
        ExprKind::Application(function, argument) => {
            visitor(function);
            visitor(argument);
        }
        ExprKind::Let { bindings, body } => {
            bindings
                .iter_mut()
                .for_each(|binding| visitor(&mut binding.value));
            visitor(body);
        }
        ExprKind::If {
            condition,
            then_branch,
            else_branch,
        } => {
            visitor(condition);
            visitor(then_branch);
            visitor(else_branch);
        }
        ExprKind::Case {
            scrutinee,
            branches,
        } => {
            visitor(scrutinee);
            branches
                .iter_mut()
                .for_each(|branch| visitor(&mut branch.value));
        }
        ExprKind::Evidence(value) => evidence(value, visitor),
        ExprKind::Coerce {
            value,
            evidence: proof,
            ..
        } => {
            visitor(value);
            evidence(proof, visitor);
        }
        ExprKind::Local(_)
        | ExprKind::Global(_)
        | ExprKind::Integer(_)
        | ExprKind::SourceInteger(_)
        | ExprKind::Number(_)
        | ExprKind::Boolean(_)
        | ExprKind::String(_)
        | ExprKind::Char(_)
        | ExprKind::Trap => {}
    }
}

fn evidence(value: &mut Evidence, visitor: &mut impl FnMut(&mut Expr)) {
    psrs_span::with_sufficient_stack(|| match &mut value.kind {
        EvidenceKind::DictionaryValue(value) => visitor(value),
        EvidenceKind::Superclass { parent, .. } => evidence(parent, visitor),
        EvidenceKind::Instance { context, .. } => context
            .iter_mut()
            .for_each(|value| evidence(value, visitor)),
        EvidenceKind::Given(_)
        | EvidenceKind::Global(_)
        | EvidenceKind::Coercible { .. }
        | EvidenceKind::Primitive { .. } => {}
    })
}
