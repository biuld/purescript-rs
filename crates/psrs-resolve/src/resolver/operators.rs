use super::names::Resolver;
use psrs_ast as ast;
use psrs_hir::{self as hir, Associativity, ExprKind, ResolvedOperator};

impl Resolver {
    pub(super) fn resolve_operator_chain(
        &mut self,
        operands: Vec<ast::Expr>,
        operators: Vec<ast::ValueOperator>,
    ) -> Option<ExprKind> {
        let operands = operands
            .into_iter()
            .map(|operand| self.resolve_expr(operand))
            .collect::<Option<Vec<_>>>()?;
        let operators = operators
            .into_iter()
            .map(|operator| self.resolve_value_operator(operator))
            .collect::<Option<Vec<_>>>()?;
        Some(ExprKind::OperatorChain {
            operands,
            operators,
        })
    }

    fn resolve_value_operator(
        &mut self,
        operator: ast::ValueOperator,
    ) -> Option<hir::ResolvedValueOperator> {
        match operator {
            ast::ValueOperator::Alias(operator) => Some(value_operator(
                self.resolve_operator(&operator.name.text, operator.span)?,
            )),
            ast::ValueOperator::Backtick { function, span } => Some(hir::ResolvedValueOperator {
                function: Box::new(self.resolve_expr(*function)?),
                operator_span: span,
                associativity: Associativity::Left,
                precedence: 10,
            }),
        }
    }

    pub(super) fn resolve_operator_section(
        &mut self,
        operator: ast::ValueOperator,
        operand: ast::Expr,
        side: ast::SectionSide,
        span: psrs_span::TextRange,
    ) -> Option<ExprKind> {
        let operator = self.resolve_value_operator(operator)?;
        let operand = self.resolve_expr(operand)?;
        let binder = self.new_local(format!("__psrs_section_{}", span.start), span);
        Some(ExprKind::OperatorSection {
            operator,
            operand: Box::new(operand),
            binder,
            side: match side {
                ast::SectionSide::Left => hir::SectionSide::Left,
                ast::SectionSide::Right => hir::SectionSide::Right,
            },
        })
    }

    pub(super) fn resolve_operator(
        &mut self,
        name: &str,
        span: psrs_span::TextRange,
    ) -> Option<ResolvedOperator> {
        let key = super::names::value_scope_key(name);
        if matches!(
            self.module_scope.select(&key),
            crate::scope::Selection::Missing
        ) {
            return self.bootstrap_operator(name, span);
        }
        let entry = self.select_scope(&key, span, super::ResolveErrorKind::UnknownName)?;
        let symbol = match entry.member {
            hir::ResolvedName::Value(symbol)
            | hir::ResolvedName::Constructor(symbol)
            | hir::ResolvedName::ValueOperator(symbol) => symbol,
            _ => unreachable!("value scope selects value identities"),
        };
        let (associativity, precedence) = entry
            .fixity
            .map(|fixity| (fixity.associativity, fixity.precedence))
            .unwrap_or((Associativity::Left, 10));
        Some(ResolvedOperator {
            symbol,
            operator_span: span,
            associativity,
            precedence,
        })
    }

    fn bootstrap_operator(
        &mut self,
        name: &str,
        span: psrs_span::TextRange,
    ) -> Option<ResolvedOperator> {
        let key = super::names::value_scope_key(name);
        let external = if key.qualifier.is_none() {
            self.external_globals
                .get(name)
                .and_then(|symbol| {
                    self.externals
                        .iter()
                        .find(|external| external.symbol == *symbol && external.name == name)
                })
                .cloned()
        } else {
            None
        };
        let Some(external) = external else {
            self.report(super::ResolveErrorKind::UnknownName, name.into(), span);
            return None;
        };
        let (associativity, precedence) = if key.namespace == hir::Namespace::ValueOperator {
            let fixity = match external.kind {
                hir::ExternalKind::Intrinsic(intrinsic) => {
                    intrinsic.descriptor().bootstrap_operator_fixity()
                }
                _ => None,
            };
            let Some(fixity) = fixity else {
                self.report(super::ResolveErrorKind::UnknownName, name.into(), span);
                return None;
            };
            if fixity.operator != name || fixity.target != hir::FixityTarget::Value(external.symbol)
            {
                self.errors.push(super::ResolveError::invalid_hir(
                    span,
                    "bootstrap operator metadata does not match its binding",
                ));
                return None;
            }
            (fixity.associativity, fixity.precedence)
        } else {
            // Every backticked identifier, including a predefined target
            // external, has the syntax-defined precedence above symbolic aliases.
            (Associativity::Left, 10)
        };
        Some(ResolvedOperator {
            symbol: external.symbol,
            operator_span: span,
            associativity,
            precedence,
        })
    }
}

fn value_operator(operator: ResolvedOperator) -> hir::ResolvedValueOperator {
    let function = hir::Expr {
        kind: ExprKind::Global(operator.symbol),
        span: operator.operator_span,
    };
    hir::ResolvedValueOperator {
        function: Box::new(function),
        operator_span: operator.operator_span,
        associativity: operator.associativity,
        precedence: operator.precedence,
    }
}
