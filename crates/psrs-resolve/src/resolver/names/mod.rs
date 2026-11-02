use super::{ResolveError, ResolveErrorKind};
use crate::scope::ScopedName;
use psrs_ast::{self as ast, ExprKind as AstExprKind};
use psrs_hir::{
    self as hir, CaseBranchCoverage, Expr, ExprKind, ExternalSymbol, LocalBinder, LocalBinding,
    LocalId, SymbolId, TypeId, TypeReference,
};
use psrs_span::TextRange;
use std::collections::{HashMap, HashSet};

mod environment;
mod module_scope;
pub(super) use module_scope::value_scope_key;
mod do_notation;
mod patterns;

pub(super) struct Resolver {
    pub(super) module_scope: crate::scope::Scope,
    pub(super) globals: HashMap<String, SymbolId>,
    pub(super) external_globals: HashMap<String, SymbolId>,
    pub(super) type_names: HashMap<ScopedName, TypeId>,
    /// Type IDs introduced by `foreign import data`, including imports. A
    /// reference to one of these is nominal and opaque.
    pub(super) opaque_types: HashSet<TypeId>,
    pub(super) externals: Vec<ExternalSymbol>,
    pub(super) imports: Vec<hir::Import>,
    pub(super) export_items: Option<ast::ExportList>,
    scopes: Vec<HashMap<String, LocalBinder>>,
    next_local: u32,
    pub(super) errors: Vec<ResolveError>,
    pub(super) warnings: Vec<super::ResolveWarning>,
}

impl Resolver {
    /// Registers a source-declared external (a `foreign import`) in the value
    /// namespace, reporting a duplicate against an existing external.
    pub(super) fn add_external(
        &mut self,
        name: String,
        symbol: SymbolId,
        external: ExternalSymbol,
        span: TextRange,
    ) {
        if let Some(previous) = self.external_globals.insert(name.clone(), symbol)
            && self.externals.iter().any(|external| {
                external.symbol == previous && external.kind.requires_checked_signature()
            })
        {
            self.errors.push(ResolveError::named(
                ResolveErrorKind::DuplicateExternal,
                name,
                span,
            ));
        }
        self.externals.push(external);
    }

    pub(super) fn resolve_expr(&mut self, expression: ast::Expr) -> Option<Expr> {
        psrs_span::with_sufficient_stack(|| self.resolve_expr_inner(expression))
    }

    fn resolve_expr_inner(&mut self, expression: ast::Expr) -> Option<Expr> {
        let span = expression.span;
        let kind = match expression.kind {
            AstExprKind::Name(name) => {
                // A leftover expression `_` is not a value. Sections and
                // object wildcards have already consumed the holes they own.
                if name.text == "_" {
                    self.report(
                        ResolveErrorKind::IncorrectAnonymousArgument,
                        name.text,
                        name.span,
                    );
                    return None;
                }
                if let Some(local) = self.lookup_local(&name.text) {
                    ExprKind::Local(local.id)
                } else {
                    ExprKind::Global(self.lookup_global(&name.text, name.span)?)
                }
            }
            AstExprKind::Integer(value) => ExprKind::Integer(value),
            AstExprKind::Number(value) => ExprKind::Number(value),
            AstExprKind::String(value) => ExprKind::String(value),
            AstExprKind::Char(value) => ExprKind::Char(value),
            AstExprKind::Array(elements) => ExprKind::Array(
                elements
                    .into_iter()
                    .map(|element| self.resolve_expr(element))
                    .collect::<Option<Vec<_>>>()?,
            ),
            AstExprKind::Record(fields) => ExprKind::Record(
                fields
                    .into_iter()
                    .map(|(label, value)| Some((label, self.resolve_expr(value)?)))
                    .collect::<Option<Vec<_>>>()?,
            ),
            AstExprKind::MatchProduct(fields) => ExprKind::MatchProduct(
                fields
                    .into_iter()
                    .map(|(label, value)| Some((label, self.resolve_expr(value)?)))
                    .collect::<Option<Vec<_>>>()?,
            ),
            AstExprKind::RecordUpdate { expression, fields } => {
                self.resolve_record_update(*expression, fields, span)?
            }
            AstExprKind::FieldAccess { expression, field } => ExprKind::FieldAccess {
                expression: Box::new(self.resolve_expr(*expression)?),
                field,
            },
            AstExprKind::Application(function, argument) => {
                let function = self.resolve_expr(*function);
                let argument = self.resolve_expr(*argument);
                ExprKind::Application(Box::new(function?), Box::new(argument?))
            }
            AstExprKind::Typed { expression, ty } => {
                let expression = self.resolve_expr(*expression);
                let ty = self.resolve_type(ty);
                ExprKind::Typed {
                    expression: Box::new(expression?),
                    ty: ty?,
                }
            }
            AstExprKind::TypeApplication { expression, ty } => {
                let expression = self.resolve_expr(*expression);
                let ty = self.resolve_type(ty);
                ExprKind::TypeApplication {
                    expression: Box::new(expression?),
                    ty: ty?,
                }
            }
            AstExprKind::Operator {
                operator,
                left,
                right,
            } => {
                let operator_span = operator.span;
                let symbol = self.lookup_global(&operator.text, operator_span);
                let left = self.resolve_expr(*left);
                let right = self.resolve_expr(*right);
                ExprKind::Operator {
                    operator: symbol?,
                    operator_span,
                    left: Box::new(left?),
                    right: Box::new(right?),
                }
            }
            AstExprKind::Negate {
                minus_span,
                expression,
            } => self.resolve_negate(minus_span, *expression)?,
            AstExprKind::OperatorChain {
                operands,
                operators,
            } => self.resolve_operator_chain(operands, operators)?,
            AstExprKind::OperatorSection {
                operator,
                operand,
                side,
            } => self.resolve_operator_section(operator, *operand, side, span)?,
            AstExprKind::Lambda { binder, body } => {
                let binder = self.new_local(binder.name, binder.span);
                self.scopes
                    .push(HashMap::from([(binder.name.clone(), binder.clone())]));
                let body = self.resolve_expr(*body);
                self.scopes.pop();
                ExprKind::Lambda {
                    binder,
                    body: Box::new(body?),
                }
            }
            AstExprKind::Do {
                qualifier,
                keyword_span,
                operation,
                value,
                continuation,
            } => {
                let function = self.sequencing_operation(
                    qualifier.as_ref(),
                    keyword_span,
                    match operation {
                        ast::DoOperation::Bind => "bind",
                        ast::DoOperation::Discard => "discard",
                    },
                );
                let value = self.resolve_expr(*value);
                let continuation = self.resolve_expr(*continuation);
                ExprKind::Do {
                    function: Box::new(function?),
                    value: Box::new(value?),
                    continuation: Box::new(continuation?),
                }
            }
            AstExprKind::Ado {
                qualifier,
                keyword_span,
                function,
                arguments,
            } => self.resolve_ado(qualifier, keyword_span, *function, arguments)?,
            AstExprKind::Let { declarations, body } => self.resolve_let(declarations, *body)?,
            AstExprKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let condition = self.resolve_expr(*condition);
                let then_branch = self.resolve_expr(*then_branch);
                let else_branch = self.resolve_expr(*else_branch);
                ExprKind::If {
                    condition: Box::new(condition?),
                    then_branch: Box::new(then_branch?),
                    else_branch: Box::new(else_branch?),
                }
            }
            AstExprKind::Case {
                scrutinee,
                branches,
            } => {
                let scrutinee = self.resolve_expr(*scrutinee)?;
                let mut lowered = Vec::with_capacity(branches.len());
                for branch in branches {
                    let mut scope = HashMap::new();
                    let pattern = self.resolve_pattern(branch.pattern, &mut scope)?;
                    let coverage = if ast_expr_is_guarded(&branch.value) {
                        CaseBranchCoverage::Guarded
                    } else {
                        CaseBranchCoverage::Source
                    };
                    self.scopes.push(scope);
                    let value = self.resolve_expr(branch.value);
                    self.scopes.pop();
                    lowered.push(hir::CaseBranch {
                        pattern,
                        value: value?,
                        span: branch.span,
                        coverage,
                    });
                }
                ExprKind::Case {
                    scrutinee: Box::new(scrutinee),
                    branches: lowered,
                }
            }
            AstExprKind::Guarded(clauses) => {
                ExprKind::Guarded(self.resolve_guarded_exprs(clauses)?)
            }
            AstExprKind::Hole(name) => ExprKind::Hole(name),
        };
        Some(Expr { kind, span })
    }

    fn resolve_record_update(
        &mut self,
        expression: ast::Expr,
        fields: Vec<ast::RecordUpdateField>,
        span: TextRange,
    ) -> Option<ExprKind> {
        let record = self.resolve_expr(expression)?;
        let binder = self.new_local("__psrs_record_update_base".to_owned(), record.span);
        let base = Expr {
            kind: ExprKind::Local(binder.id),
            span: record.span,
        };
        let fields = self.resolve_record_update_fields(&base, fields)?;
        let body = Expr {
            kind: ExprKind::RecordUpdate {
                expression: Box::new(base),
                fields,
            },
            span,
        };
        Some(ExprKind::Let {
            bindings: vec![LocalBinding {
                binder,
                value: record,
                span,
            }],
            body: Box::new(body),
        })
    }

    fn resolve_record_update_fields(
        &mut self,
        base: &Expr,
        fields: Vec<ast::RecordUpdateField>,
    ) -> Option<Vec<(String, Expr)>> {
        fields
            .into_iter()
            .map(|field| {
                let label = field.label;
                let value = match field.value {
                    ast::RecordUpdateValue::Nested {
                        fields,
                        span: value_span,
                    } => {
                        let nested_record = Expr {
                            kind: ExprKind::FieldAccess {
                                expression: Box::new(base.clone()),
                                field: label.clone(),
                            },
                            span: value_span,
                        };
                        let nested_fields =
                            self.resolve_record_update_fields(&nested_record, fields)?;
                        Expr {
                            kind: ExprKind::RecordUpdate {
                                expression: Box::new(nested_record),
                                fields: nested_fields,
                            },
                            span: value_span,
                        }
                    }
                    ast::RecordUpdateValue::Expression(value) => self.resolve_expr(value)?,
                };
                Some((label, value))
            })
            .collect()
    }

    pub(super) fn lookup_local(&self, name: &str) -> Option<&LocalBinder> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    pub(super) fn lookup_global(&mut self, text: &str, span: TextRange) -> Option<SymbolId> {
        let key = module_scope::value_scope_key(text);
        // Raw compiler intrinsics are a target bootstrap boundary, available
        // only when source scope contributes no declaration of the name.
        if key.qualifier.is_none()
            && matches!(
                self.module_scope.select(&key),
                crate::scope::Selection::Missing
            )
            && let Some(symbol) = self.external_globals.get(text)
        {
            return Some(*symbol);
        }
        let selected = self.select_scope(&key, span, ResolveErrorKind::UnknownName)?;
        match selected.member {
            hir::ResolvedName::Value(symbol)
            | hir::ResolvedName::Constructor(symbol)
            | hir::ResolvedName::ValueOperator(symbol) => Some(symbol),
            _ => unreachable!("value scope keys select value identities"),
        }
    }

    pub(super) fn new_local(&mut self, name: String, span: TextRange) -> LocalBinder {
        let id = LocalId(self.next_local);
        self.next_local += 1;
        LocalBinder { id, name, span }
    }

    pub(super) fn report(&mut self, kind: ResolveErrorKind, name: String, span: TextRange) {
        self.errors.push(ResolveError::named(kind, name, span));
    }
}

mod guards;
mod negate;
mod util;

fn ast_expr_is_guarded(expression: &ast::Expr) -> bool {
    match &expression.kind {
        AstExprKind::Guarded(_) => true,
        AstExprKind::Let { body, .. } => ast_expr_is_guarded(body),
        _ => false,
    }
}

pub(super) use util::{PRIM_TYPES, builtin_type, is_uppercase, split_qualified};
