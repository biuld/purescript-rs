use super::*;

pub(super) fn rename_expr(expression: Expr, mapping: &HashMap<LocalId, LocalId>) -> Expr {
    let span = expression.span;
    let kind = match expression.kind {
        ExprKind::Do {
            function,
            value,
            continuation,
        } => ExprKind::Do {
            function: Box::new(rename_expr(*function, mapping)),
            value: Box::new(rename_expr(*value, mapping)),
            continuation: Box::new(rename_expr(*continuation, mapping)),
        },
        ExprKind::Ado(plan) => {
            ExprKind::Ado(Box::new((*plan).map(|child| rename_expr(child, mapping))))
        }
        ExprKind::Local(id) => ExprKind::Local(mapping.get(&id).copied().unwrap_or(id)),
        ExprKind::Array(elements) => ExprKind::Array(
            elements
                .into_iter()
                .map(|element| rename_expr(element, mapping))
                .collect(),
        ),
        ExprKind::Record(fields) => ExprKind::Record(
            fields
                .into_iter()
                .map(|(label, value)| (label, rename_expr(value, mapping)))
                .collect(),
        ),
        ExprKind::MatchProduct(fields) => ExprKind::MatchProduct(
            fields
                .into_iter()
                .map(|(label, value)| (label, rename_expr(value, mapping)))
                .collect(),
        ),
        ExprKind::RecordUpdate { expression, fields } => ExprKind::RecordUpdate {
            expression: Box::new(rename_expr(*expression, mapping)),
            fields: fields
                .into_iter()
                .map(|(label, value)| (label, rename_expr(value, mapping)))
                .collect(),
        },
        ExprKind::FieldAccess { expression, field } => ExprKind::FieldAccess {
            expression: Box::new(rename_expr(*expression, mapping)),
            field,
        },
        ExprKind::Application(function, argument) => ExprKind::Application(
            Box::new(rename_expr(*function, mapping)),
            Box::new(rename_expr(*argument, mapping)),
        ),
        ExprKind::Typed { expression, ty } => ExprKind::Typed {
            expression: Box::new(rename_expr(*expression, mapping)),
            ty,
        },
        ExprKind::TypeApplication { expression, ty } => ExprKind::TypeApplication {
            expression: Box::new(rename_expr(*expression, mapping)),
            ty,
        },
        ExprKind::Operator {
            operator,
            operator_span,
            left,
            right,
        } => ExprKind::Operator {
            operator,
            operator_span,
            left: Box::new(rename_expr(*left, mapping)),
            right: Box::new(rename_expr(*right, mapping)),
        },
        ExprKind::Negate {
            function,
            minus_span,
            expression,
        } => ExprKind::Negate {
            function: Box::new(rename_expr(*function, mapping)),
            minus_span,
            expression: Box::new(rename_expr(*expression, mapping)),
        },
        ExprKind::OperatorChain {
            operands,
            operators,
        } => ExprKind::OperatorChain {
            operands: operands
                .into_iter()
                .map(|operand| rename_expr(operand, mapping))
                .collect(),
            operators: operators
                .into_iter()
                .map(|mut operator| {
                    operator.function = Box::new(rename_expr(*operator.function, mapping));
                    operator
                })
                .collect(),
        },
        ExprKind::OperatorSection {
            operator,
            operand,
            binder,
            side,
        } => ExprKind::OperatorSection {
            operator: hir::ResolvedValueOperator {
                function: Box::new(rename_expr(*operator.function, mapping)),
                ..operator
            },
            operand: Box::new(rename_expr(*operand, mapping)),
            binder: rename_binder(binder, mapping),
            side,
        },
        ExprKind::Lambda { binder, body } => ExprKind::Lambda {
            binder: rename_binder(binder, mapping),
            body: Box::new(rename_expr(*body, mapping)),
        },
        ExprKind::Let { bindings, body } => ExprKind::Let {
            bindings: bindings
                .into_iter()
                .map(|binding| rename_binding(binding, mapping))
                .collect(),
            body: Box::new(rename_expr(*body, mapping)),
        },
        ExprKind::If {
            condition,
            then_branch,
            else_branch,
        } => ExprKind::If {
            condition: Box::new(rename_expr(*condition, mapping)),
            then_branch: Box::new(rename_expr(*then_branch, mapping)),
            else_branch: Box::new(rename_expr(*else_branch, mapping)),
        },
        ExprKind::Case {
            scrutinee,
            branches,
        } => ExprKind::Case {
            scrutinee: Box::new(rename_expr(*scrutinee, mapping)),
            branches: branches
                .into_iter()
                .map(|branch| CaseBranch {
                    pattern: rename_pattern(branch.pattern, mapping),
                    value: rename_expr(branch.value, mapping),
                    ..branch
                })
                .collect(),
        },
        ExprKind::Guarded(clauses) => ExprKind::Guarded(
            clauses
                .into_iter()
                .map(|clause| rename_guarded(clause, mapping))
                .collect(),
        ),
        leaf @ (ExprKind::Global(_)
        | ExprKind::Integer(_)
        | ExprKind::Number(_)
        | ExprKind::String(_)
        | ExprKind::Char(_)
        | ExprKind::Hole(_)) => leaf,
    };
    Expr { kind, span }
}

fn rename_guarded(clause: GuardedExpr, mapping: &HashMap<LocalId, LocalId>) -> GuardedExpr {
    GuardedExpr {
        guards: clause
            .guards
            .into_iter()
            .map(|guard| match guard {
                Guard::Boolean(expression) => Guard::Boolean(rename_expr(expression, mapping)),
                Guard::Pattern { pattern, value } => Guard::Pattern {
                    pattern: rename_pattern(pattern, mapping),
                    value: rename_expr(value, mapping),
                },
                Guard::Let { bindings, span } => Guard::Let {
                    bindings: bindings
                        .into_iter()
                        .map(|binding| rename_binding(binding, mapping))
                        .collect(),
                    span,
                },
            })
            .collect(),
        value: rename_expr(clause.value, mapping),
        where_bindings: clause
            .where_bindings
            .into_iter()
            .map(|binding| rename_binding(binding, mapping))
            .collect(),
        span: clause.span,
    }
}

fn rename_binding(binding: LocalBinding, mapping: &HashMap<LocalId, LocalId>) -> LocalBinding {
    LocalBinding {
        binder: rename_binder(binding.binder, mapping),
        value: rename_expr(binding.value, mapping),
        span: binding.span,
    }
}

fn rename_binder(binder: LocalBinder, mapping: &HashMap<LocalId, LocalId>) -> LocalBinder {
    LocalBinder {
        id: mapping.get(&binder.id).copied().unwrap_or(binder.id),
        ..binder
    }
}

pub(super) fn rename_pattern(pattern: Pattern, mapping: &HashMap<LocalId, LocalId>) -> Pattern {
    let kind = match pattern.kind {
        PatternKind::Wildcard => PatternKind::Wildcard,
        PatternKind::Boolean(value) => PatternKind::Boolean(value),
        PatternKind::Integer(value) => PatternKind::Integer(value),
        PatternKind::Number(value) => PatternKind::Number(value),
        PatternKind::String(value) => PatternKind::String(value),
        PatternKind::Char(value) => PatternKind::Char(value),
        PatternKind::Array(elements) => PatternKind::Array(
            elements
                .into_iter()
                .map(|element| rename_pattern(element, mapping))
                .collect(),
        ),
        PatternKind::Var(binder) => PatternKind::Var(rename_binder(binder, mapping)),
        PatternKind::Named { binder, pattern } => PatternKind::Named {
            binder: rename_binder(binder, mapping),
            pattern: Box::new(rename_pattern(*pattern, mapping)),
        },
        PatternKind::Typed { pattern, ty } => PatternKind::Typed {
            pattern: Box::new(rename_pattern(*pattern, mapping)),
            ty,
        },
        PatternKind::Constructor {
            symbol,
            name_span,
            arguments,
        } => PatternKind::Constructor {
            symbol,
            name_span,
            arguments: arguments
                .into_iter()
                .map(|argument| rename_pattern(argument, mapping))
                .collect(),
        },
        PatternKind::Record { fields, mode } => PatternKind::Record {
            fields: fields
                .into_iter()
                .map(|(label, field)| (label, rename_pattern(field, mapping)))
                .collect(),
            mode,
        },
        PatternKind::OperatorChain {
            operands,
            operators,
        } => PatternKind::OperatorChain {
            operands: operands
                .into_iter()
                .map(|operand| rename_pattern(operand, mapping))
                .collect(),
            operators,
        },
    };
    Pattern { kind, ..pattern }
}
