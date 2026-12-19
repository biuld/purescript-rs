//! The shared Eq/Ord field traversal, matching the official deriving rule.
//! Closed records expose their leaves in canonical label order; an open row
//! remains one ordinary class obligation so its unknown fields are preserved.

use super::syntax::field_expr;
use super::*;

pub(super) fn needs_higher_kinded_comparison(ty: &hir::Type) -> bool {
    let mut needed = false;
    visit_leaves(ty, &mut Vec::new(), &mut |_, leaf| {
        needed |= is_applied_variable(leaf);
    });
    needed
}

pub(super) fn field_comparisons(
    fields: &[hir::Type],
    left: &[hir::LocalBinder],
    right: &[hir::LocalBinder],
    method: SymbolId,
    higher_kinded_method: Option<SymbolId>,
    span: TextRange,
) -> Vec<hir::Expr> {
    let mut tests = Vec::new();
    for ((field, left), right) in fields.iter().zip(left).zip(right) {
        visit_leaves(field, &mut Vec::new(), &mut |path, leaf| {
            // These accesses are generated at the local derive site; an alias
            // field can originate in a different module.
            let project = |binder: &hir::LocalBinder| {
                path.iter()
                    .fold(local_expr(binder.id, span), |value, field| {
                        field_expr(value, &field.label, span)
                    })
            };
            let selected = if is_applied_variable(leaf) {
                higher_kinded_method.unwrap_or(method)
            } else {
                method
            };
            tests.push(apply_expr(
                apply_expr(global_expr(selected, span), project(left), span),
                project(right),
                span,
            ));
        });
    }
    tests
}

fn visit_leaves<'a>(
    ty: &'a hir::Type,
    path: &mut Vec<&'a hir::TypeField>,
    visit: &mut impl FnMut(&[&'a hir::TypeField], &'a hir::Type),
) {
    let ty = unkinded(ty);
    if let Some(mut fields) = closed_record_fields(ty) {
        fields.sort_by(|left, right| left.label.cmp(&right.label));
        for field in fields {
            path.push(field);
            visit_leaves(&field.ty, path, visit);
            path.pop();
        }
    } else {
        visit(path, ty);
    }
}

fn unkinded(mut ty: &hir::Type) -> &hir::Type {
    while let hir::TypeKind::Kinded { expression, .. } = &ty.kind {
        ty = expression;
    }
    ty
}

fn closed_record_fields(ty: &hir::Type) -> Option<Vec<&hir::TypeField>> {
    match &ty.kind {
        hir::TypeKind::Record { fields, tail } => closed_row_fields(fields, tail.as_deref()),
        hir::TypeKind::Application(head, row)
            if matches!(
                unkinded(head).kind,
                hir::TypeKind::Constructor(hir::BuiltinType::Record)
            ) =>
        {
            let hir::TypeKind::Row { fields, tail } = &unkinded(row).kind else {
                return None;
            };
            closed_row_fields(fields, tail.as_deref())
        }
        _ => None,
    }
}

fn closed_row_fields<'a>(
    fields: &'a [hir::TypeField],
    mut tail: Option<&'a hir::Type>,
) -> Option<Vec<&'a hir::TypeField>> {
    let mut result = fields.iter().collect::<Vec<_>>();
    while let Some(row) = tail {
        let hir::TypeKind::Row { fields, tail: rest } = &unkinded(row).kind else {
            return None;
        };
        result.extend(fields);
        tail = rest.as_deref();
    }
    Some(result)
}
