use super::{Expr, ExprKind};
use crate::{LowerError, Operator, lower_expr, lower_name};
use psrs_cst::{self as cst, ExprKind as CstExprKind};
use psrs_span::TextRange;

/// Symbolic aliases receive declaration fixity; backtick functions have
/// syntax-defined fixity and retain their unresolved expression until P3.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueOperator {
    Alias(Operator),
    Backtick {
        function: Box<Expr>,
        span: TextRange,
    },
}

pub(crate) fn lower_value_operator(
    operator: cst::ValueOperator,
) -> Result<ValueOperator, LowerError> {
    Ok(match operator {
        cst::ValueOperator::Alias(name) => ValueOperator::Alias(Operator {
            span: name.span,
            name: lower_name(name),
        }),
        cst::ValueOperator::Backtick {
            open_backtick_span,
            function,
            close_backtick_span,
        } => ValueOperator::Backtick {
            function: Box::new(lower_expr(*function)?),
            span: TextRange::new(open_backtick_span.start, close_backtick_span.end),
        },
    })
}

pub(crate) fn lower_operator_chain(expression: cst::Expr) -> Result<Expr, LowerError> {
    let span = expression.span;
    let mut operands = Vec::new();
    let mut operators = Vec::new();
    collect_operator_chain(expression, &mut operands, &mut operators)?;
    Ok(Expr {
        kind: ExprKind::OperatorChain {
            operands,
            operators,
        },
        span,
    })
}

fn collect_operator_chain(
    expression: cst::Expr,
    operands: &mut Vec<Expr>,
    operators: &mut Vec<ValueOperator>,
) -> Result<(), LowerError> {
    psrs_span::with_sufficient_stack(|| collect_inner(expression, operands, operators))
}

fn collect_inner(
    expression: cst::Expr,
    operands: &mut Vec<Expr>,
    operators: &mut Vec<ValueOperator>,
) -> Result<(), LowerError> {
    let span = expression.span;
    match expression.kind {
        CstExprKind::Operator {
            operator,
            left,
            right,
        } => {
            collect_operator_chain(*left, operands, operators)?;
            operators.push(lower_value_operator(cst::ValueOperator::Alias(operator))?);
            collect_operator_chain(*right, operands, operators)
        }
        CstExprKind::Backtick {
            left,
            open_backtick_span,
            function,
            close_backtick_span,
            right,
        } => {
            collect_operator_chain(*left, operands, operators)?;
            operators.push(lower_value_operator(cst::ValueOperator::Backtick {
                open_backtick_span,
                function,
                close_backtick_span,
            })?);
            collect_operator_chain(*right, operands, operators)
        }
        kind => {
            operands.push(lower_expr(cst::Expr { kind, span })?);
            Ok(())
        }
    }
}
