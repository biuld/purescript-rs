use super::*;

impl Resolver {
    pub(super) fn sequencing_operation(
        &mut self,
        qualifier: Option<&ast::Name>,
        keyword_span: TextRange,
        operation: &str,
    ) -> Option<Expr> {
        let name = ast::Name {
            text: qualifier.map_or_else(
                || operation.to_owned(),
                |q| format!("{}.{operation}", q.text),
            ),
            span: qualifier.map_or(keyword_span, |q| {
                TextRange::new(q.span.start, keyword_span.end)
            }),
        };
        self.resolve_expr(ast::Expr {
            span: name.span,
            kind: AstExprKind::Name(name),
        })
    }

    pub(super) fn resolve_ado(
        &mut self,
        qualifier: Option<ast::Name>,
        keyword_span: TextRange,
        function: ast::Expr,
        arguments: Vec<ast::Expr>,
    ) -> Option<ExprKind> {
        // Arguments are resolved outside the abstraction's lambda/let scopes.
        // The existing expression resolver owns every binder's entry and exit.
        let arguments = arguments
            .into_iter()
            .map(|value| self.resolve_expr(value))
            .collect::<Option<Vec<_>>>();
        let function = self.resolve_expr(function);
        let mut arguments = arguments?.into_iter();
        let function = function?;
        let plan = match arguments.next() {
            None => hir::Ado::Pure {
                pure: self.sequencing_operation(qualifier.as_ref(), keyword_span, "pure")?,
                value: function,
            },
            Some(first) => {
                let map = self.sequencing_operation(qualifier.as_ref(), keyword_span, "map")?;
                let mut rest = Vec::new();
                for argument in arguments {
                    let apply =
                        self.sequencing_operation(qualifier.as_ref(), keyword_span, "apply")?;
                    rest.push((apply, argument));
                }
                hir::Ado::Map {
                    map,
                    function,
                    first,
                    rest,
                }
            }
        };
        Some(ExprKind::Ado(Box::new(plan)))
    }
}
