use super::*;

pub(super) fn collect_expr_ids(expression: &Expr, ids: &mut HashSet<LocalId>) {
    match &expression.kind {
        ExprKind::Do {
            function,
            value,
            continuation,
        } => {
            for child in [function, value, continuation] {
                collect_expr_ids(child, ids);
            }
        }
        ExprKind::Ado(plan) => plan.visit(|child| collect_expr_ids(child, ids)),
        ExprKind::Lambda { binder, body } => {
            ids.insert(binder.id);
            collect_expr_ids(body, ids);
        }
        ExprKind::Let { bindings, body } => {
            for binding in bindings {
                ids.insert(binding.binder.id);
                collect_expr_ids(&binding.value, ids);
            }
            collect_expr_ids(body, ids);
        }
        ExprKind::If {
            condition,
            then_branch,
            else_branch,
        } => {
            collect_expr_ids(condition, ids);
            collect_expr_ids(then_branch, ids);
            collect_expr_ids(else_branch, ids);
        }
        ExprKind::Case {
            scrutinee,
            branches,
        } => {
            collect_expr_ids(scrutinee, ids);
            for branch in branches {
                collect_pattern_ids(&branch.pattern, ids);
                collect_expr_ids(&branch.value, ids);
            }
        }
        ExprKind::Guarded(clauses) => {
            for clause in clauses {
                collect_guarded_ids(clause, ids);
            }
        }
        ExprKind::Array(elements) => {
            for element in elements {
                collect_expr_ids(element, ids);
            }
        }
        ExprKind::Record(fields) | ExprKind::MatchProduct(fields) => {
            for (_, value) in fields {
                collect_expr_ids(value, ids);
            }
        }
        ExprKind::RecordUpdate { expression, fields } => {
            collect_expr_ids(expression, ids);
            for (_, value) in fields {
                collect_expr_ids(value, ids);
            }
        }
        ExprKind::FieldAccess { expression, .. }
        | ExprKind::Typed { expression, .. }
        | ExprKind::TypeApplication { expression, .. } => {
            collect_expr_ids(expression, ids);
        }
        ExprKind::Application(function, argument) => {
            collect_expr_ids(function, ids);
            collect_expr_ids(argument, ids);
        }
        ExprKind::Operator { left, right, .. } => {
            collect_expr_ids(left, ids);
            collect_expr_ids(right, ids);
        }
        ExprKind::Negate {
            function,
            expression,
            ..
        } => {
            collect_expr_ids(function, ids);
            collect_expr_ids(expression, ids);
        }
        ExprKind::OperatorChain {
            operands,
            operators,
        } => {
            for operand in operands {
                collect_expr_ids(operand, ids);
            }
            for operator in operators {
                collect_expr_ids(&operator.function, ids);
            }
        }
        ExprKind::OperatorSection {
            operator,
            operand,
            binder,
            ..
        } => {
            collect_expr_ids(&operator.function, ids);
            ids.insert(binder.id);
            collect_expr_ids(operand, ids);
        }
        ExprKind::Local(_)
        | ExprKind::Global(_)
        | ExprKind::Integer(_)
        | ExprKind::Number(_)
        | ExprKind::String(_)
        | ExprKind::Char(_)
        | ExprKind::Hole(_) => {}
    }
}

fn collect_guarded_ids(clause: &GuardedExpr, ids: &mut HashSet<LocalId>) {
    for binding in &clause.where_bindings {
        ids.insert(binding.binder.id);
        collect_expr_ids(&binding.value, ids);
    }
    for guard in &clause.guards {
        match guard {
            Guard::Boolean(expression) => collect_expr_ids(expression, ids),
            Guard::Pattern { pattern, value } => {
                collect_expr_ids(value, ids);
                collect_pattern_ids(pattern, ids);
            }
            Guard::Let { bindings, .. } => {
                for binding in bindings {
                    ids.insert(binding.binder.id);
                    collect_expr_ids(&binding.value, ids);
                }
            }
        }
    }
    collect_expr_ids(&clause.value, ids);
}

pub(super) fn collect_pattern_ids(pattern: &Pattern, ids: &mut HashSet<LocalId>) {
    match &pattern.kind {
        PatternKind::Var(binder) => {
            ids.insert(binder.id);
        }
        PatternKind::Named { binder, pattern } => {
            ids.insert(binder.id);
            collect_pattern_ids(pattern, ids);
        }
        PatternKind::Array(elements) => {
            for element in elements {
                collect_pattern_ids(element, ids);
            }
        }
        PatternKind::Typed { pattern, .. } => collect_pattern_ids(pattern, ids),
        PatternKind::Constructor { arguments, .. } => {
            for argument in arguments {
                collect_pattern_ids(argument, ids);
            }
        }
        PatternKind::Record { fields, .. } => {
            for (_, field) in fields {
                collect_pattern_ids(field, ids);
            }
        }
        PatternKind::OperatorChain { operands, .. } => {
            for operand in operands {
                collect_pattern_ids(operand, ids);
            }
        }
        PatternKind::Wildcard
        | PatternKind::Boolean(_)
        | PatternKind::Integer(_)
        | PatternKind::Number(_)
        | PatternKind::String(_)
        | PatternKind::Char(_) => {}
    }
}
