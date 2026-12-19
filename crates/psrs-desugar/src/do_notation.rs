use psrs_hir::{Ado, Expr, ExprKind};
use psrs_span::TextRange;

pub(super) fn application(function: Expr, argument: Expr, span: TextRange) -> Expr {
    Expr {
        kind: ExprKind::Application(Box::new(function), Box::new(argument)),
        span,
    }
}

pub(super) fn ado(plan: Ado, span: TextRange) -> Expr {
    match plan {
        Ado::Pure { pure, value } => application(pure, value, span),
        Ado::Map {
            map,
            function,
            first,
            rest,
        } => {
            let head = application(application(map, function, span), first, span);
            rest.into_iter().fold(head, |value, (apply, argument)| {
                application(application(apply, value, span), argument, span)
            })
        }
    }
}
