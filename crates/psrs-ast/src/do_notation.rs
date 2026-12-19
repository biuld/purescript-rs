use super::{Binder, Expr, ExprKind, LowerError, Name};
use psrs_cst as cst;
use psrs_span::TextRange;

/// The source operation at a scoped do step, interpreted only by ordinary
/// name resolution. P4 subsequently constructs its application.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoOperation {
    Bind,
    Discard,
}

/// Normalizes lexical binders and let groups without constructing library calls.
pub(super) fn lower_do(
    qualifier: Option<cst::DoQualifier>,
    statements: Vec<cst::DoStatement>,
    do_keyword_span: TextRange,
    span: TextRange,
) -> Result<Expr, LowerError> {
    let qualifier = qualifier.map(|q| Name {
        text: q.module.text,
        span: q.module.span,
    });
    let terminal_value = matches!(statements.as_slice(), [cst::DoStatement::Discard(_)]);
    let mut expression = normalize_do(&statements, &qualifier, do_keyword_span, span)?;
    // Erasing a no-op block must not retag its user's value as generated syntax.
    if !terminal_value {
        expression.span = span;
    }
    Ok(expression)
}

fn normalize_do(
    statements: &[cst::DoStatement],
    qualifier: &Option<Name>,
    do_keyword_span: TextRange,
    span: TextRange,
) -> Result<Expr, LowerError> {
    let Some((statement, rest)) = statements.split_first() else {
        return Err(LowerError::new(span, "an empty `do` block is not allowed"));
    };
    match statement {
        cst::DoStatement::Let { declarations, .. } => {
            if rest.is_empty() {
                return Err(LowerError::coded(
                    span,
                    "InvalidDoLet",
                    "a `do` block cannot end with a `let` statement",
                ));
            }
            for declaration in declarations {
                if let cst::Declaration::Value(value) = declaration {
                    check_do_binding_name(&value.name)?;
                }
            }
            let body = normalize_do(rest, qualifier, do_keyword_span, span)?;
            super::local::lower_local_declarations(declarations.clone(), body, span)
        }
        cst::DoStatement::Discard(value) => {
            if rest.is_empty() {
                return super::lower_expr(value.clone());
            }
            let value = super::lower_expr(value.clone())?;
            let value_span = value.span;
            let body = normalize_do(rest, qualifier, do_keyword_span, span)?;
            let continuation = wildcard_lambda(value_span, body);
            Ok(Expr {
                kind: ExprKind::Do {
                    qualifier: qualifier.clone(),
                    keyword_span: do_keyword_span,
                    operation: DoOperation::Discard,
                    value: Box::new(value),
                    continuation: Box::new(continuation),
                },
                span,
            })
        }
        cst::DoStatement::Bind { pattern, value, .. } => {
            if rest.is_empty() {
                return Err(LowerError::coded(
                    span,
                    "InvalidDoBind",
                    "a `do` block cannot end with a `<-` statement",
                ));
            }
            super::expr::visit_pattern_binders(pattern, &mut check_do_binding_name)?;
            let value = super::lower_expr(value.clone())?;
            let body = normalize_do(rest, qualifier, do_keyword_span, span)?;
            let continuation = super::expr::lower_pattern_lambda(pattern.clone(), body)?;
            Ok(Expr {
                kind: ExprKind::Do {
                    qualifier: qualifier.clone(),
                    keyword_span: do_keyword_span,
                    operation: DoOperation::Bind,
                    value: Box::new(value),
                    continuation: Box::new(continuation),
                },
                span,
            })
        }
    }
}

/// Retains independent arguments separately from the normalized result
/// abstraction. Name resolution and P4 construct the applicative operations.
pub(super) fn lower_ado(
    qualifier: Option<cst::DoQualifier>,
    statements: Vec<cst::DoStatement>,
    result: cst::Expr,
    keyword_span: TextRange,
    span: TextRange,
) -> Result<Expr, LowerError> {
    let yield_expr = super::lower_expr(result)?;
    let mut function = yield_expr;
    let mut arguments: Vec<Expr> = Vec::new();
    for statement in statements.iter().rev() {
        match statement {
            cst::DoStatement::Let { declarations, .. } => {
                function =
                    super::local::lower_local_declarations(declarations.clone(), function, span)?;
            }
            cst::DoStatement::Discard(value) => {
                let value = super::lower_expr(value.clone())?;
                let value_span = value.span;
                arguments.insert(0, value);
                function = wildcard_lambda(value_span, function);
            }
            cst::DoStatement::Bind { pattern, value, .. } => {
                let value = super::lower_expr(value.clone())?;
                arguments.insert(0, value);
                function = super::expr::lower_pattern_lambda(pattern.clone(), function)?;
            }
        }
    }
    Ok(Expr {
        kind: ExprKind::Ado {
            qualifier: qualifier.map(|q| Name {
                text: q.module.text,
                span: q.module.span,
            }),
            keyword_span,
            function: Box::new(function),
            arguments,
        },
        span,
    })
}

fn wildcard_lambda(span: TextRange, body: Expr) -> Expr {
    let binder = Binder {
        name: format!("$psrs_do_wildcard_{}", span.start),
        span,
    };
    super::lower_lambda(binder, body)
}

fn check_do_binding_name(name: &cst::CstName) -> Result<(), LowerError> {
    if matches!(name.text.as_str(), "bind" | "discard") {
        Err(LowerError::coded(
            name.span,
            "CannotUseBindWithDo",
            "a do binding cannot be named bind or discard",
        ))
    } else {
        Ok(())
    }
}
