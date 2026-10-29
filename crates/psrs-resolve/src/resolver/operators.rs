use super::names::Resolver;
use psrs_ast as ast;
use psrs_hir::{
    self as hir, Associativity, ExprKind, LocalId, ModuleId, ResolvedOperator, SymbolId,
};

impl Resolver {
    pub(super) fn resolve_operator_chain(
        &mut self,
        operands: Vec<ast::Expr>,
        operators: Vec<ast::Operator>,
    ) -> Option<ExprKind> {
        let operands = operands
            .into_iter()
            .map(|operand| self.resolve_expr(operand))
            .collect::<Option<Vec<_>>>()?;
        let operators = operators
            .into_iter()
            .map(|operator| self.resolve_chain_operator(&operator.name.text, operator.span))
            .collect::<Option<Vec<_>>>()?;
        Some(ExprKind::OperatorChain {
            operands,
            operators,
        })
    }

    pub(super) fn resolve_operator_section(
        &mut self,
        operator: ast::Name,
        operand: ast::Expr,
        side: ast::SectionSide,
        span: psrs_span::TextRange,
    ) -> Option<ExprKind> {
        let operator = self.resolve_chain_operator(&operator.text, operator.span)?;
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
            local: None,
            operator_span: span,
            associativity,
            precedence,
        })
    }

    /// A backticked identifier is the value itself, not a fixity declaration.
    /// A name in scope wins. Otherwise the operator is the global of that name.
    fn resolve_chain_operator(
        &mut self,
        name: &str,
        span: psrs_span::TextRange,
    ) -> Option<ResolvedOperator> {
        if let Some(local) = self.lookup_local(name).map(|binder| binder.id) {
            return Some(local_operator(local, span));
        }
        self.resolve_operator(name, span)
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
            local: None,
            operator_span: span,
            associativity,
            precedence,
        })
    }
}

/// Backticked values sit above the symbolic operator table, left-associative.
fn local_operator(local: LocalId, span: psrs_span::TextRange) -> ResolvedOperator {
    ResolvedOperator {
        symbol: SymbolId::new(ModuleId::INTRINSICS, u32::MAX),
        local: Some(local),
        operator_span: span,
        associativity: Associativity::Left,
        precedence: 10,
    }
}
