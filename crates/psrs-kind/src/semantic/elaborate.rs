//! Shared semantic inference and provisional source-kind elaboration.

use super::*;

/// Refines an alias-free provisional kind before generalization. Local heads
/// share live solver cells; imported heads enter through lexical closure.
/// Unlike explicit checked-input validation, this source boundary synthesizes
/// implicit arguments. It does not certify unrelated producer bindings or the
/// original source before synonym expansion.
pub(crate) fn elaborate_source_kind(
    state: &mut KindState,
    term: &Kind,
    schemes: &HashMap<TypeId, crate::KindScheme>,
    local: &HashMap<TypeId, psrs_hir::ModuleId>,
    span: TextRange,
) -> Result<Kind, SemanticKindError> {
    let environment = CheckedKindEnv::default();
    let saved = state.clone();
    let mut checker = Checker::new(state, &environment);
    checker.context = Context::Source { schemes, local };
    let result = checker.check_type_term(term, span);
    if result.is_err() {
        *checker.state = saved;
    }
    result
}

impl Checker<'_> {
    pub(super) fn elaborate(
        &mut self,
        term: &Kind,
        span: TextRange,
    ) -> Result<KindedType, SemanticKindError> {
        self.state
            .validate_variables(term, span)
            .map_err(SemanticKindError::InvalidContext)?;
        if let Kind::Variable(id) = term {
            return Ok(KindedType {
                ty: term.clone(),
                kind: self.infer_variable(*id, span)?,
            });
        }
        let term = self.state.resolve(term.clone());
        let (ty, kind) = match term {
            Kind::Variable(_) => unreachable!(),
            Kind::Builtin(builtin) => (Kind::Builtin(builtin), crate::primitive_kind(builtin)),
            Kind::Named(id) => (Kind::Named(id), self.constructor_kind(id, span)?),
            Kind::IntegerLiteral(value) => {
                (Kind::IntegerLiteral(value), Kind::Builtin(BuiltinType::Int))
            }
            Kind::SymbolLiteral(value) => (
                Kind::SymbolLiteral(value),
                Kind::Builtin(BuiltinType::Symbol),
            ),
            Kind::TypeVariable(_) => {
                return Err(malformed(
                    span,
                    "unresolved type variable in a semantic term",
                ));
            }
            Kind::Function(parameter, result) => {
                let parameter = self.check_type_term(&parameter, span)?;
                let result = self.check_type_term(&result, span)?;
                (
                    Kind::Function(Box::new(parameter), Box::new(result)),
                    crate::type_kind(),
                )
            }
            Kind::App(function, argument) => {
                let function = self.elaborate(&function, span)?;
                let function = self.source_instance(function, span)?;
                let Kind::Function(parameter, result) = self.state.resolve(function.kind) else {
                    return Err(malformed(
                        span,
                        "semantic type application requires an instantiated arrow kind",
                    ));
                };
                let argument = self.elaborate(&argument, span)?;
                self.state.unify(argument.kind, *parameter, span)?;
                (
                    Kind::app(function.ty, argument.ty),
                    self.state.resolve(*result),
                )
            }
            Kind::KindApplication(function, argument) => {
                let function = self.elaborate(&function, span)?;
                let Kind::ForAll {
                    variable,
                    kind: parameter,
                    body,
                    ..
                } = self.state.resolve(function.kind)
                else {
                    return Err(malformed(
                        span,
                        "semantic kind application requires a quantified kind",
                    ));
                };
                let argument = self.elaborate(&argument, span)?;
                self.state.unify(argument.kind, *parameter, span)?;
                let result =
                    crate::substitute(&body, &HashMap::from([(variable, argument.ty.clone())]));
                (
                    Kind::KindApplication(Box::new(function.ty), Box::new(argument.ty)),
                    self.state.resolve(result),
                )
            }
            Kind::ForAll {
                variable,
                visible,
                kind,
                body,
            } => {
                let kind = self.check_type_term(&kind, span)?;
                let checkpoint = self.state.begin_scope();
                let fresh = self.state.fresh_with_kind(kind.clone());
                let Kind::Variable(id) = fresh else {
                    unreachable!()
                };
                self.state.make_rigid(id);
                let body = crate::substitute(&body, &HashMap::from([(variable, fresh)]));
                let result = self.check_type_term(&body, span).map(|body| Kind::ForAll {
                    variable: id,
                    visible,
                    kind: Box::new(kind),
                    body: Box::new(body),
                });
                let ty = match result {
                    Ok(ty) => self
                        .state
                        .finish_scope(checkpoint, &[ty], span)?
                        .pop()
                        .unwrap(),
                    Err(error) => {
                        self.state.abort_scope(checkpoint, span)?;
                        return Err(error);
                    }
                };
                (ty, crate::type_kind())
            }
            Kind::Constrained {
                mut constraints,
                body,
            } => {
                for constraint in &mut constraints {
                    let mut predicate = Kind::Named(constraint.class_id);
                    for argument in &constraint.kind_arguments {
                        predicate =
                            Kind::KindApplication(Box::new(predicate), Box::new(argument.clone()));
                    }
                    for argument in &constraint.arguments {
                        predicate = Kind::app(predicate, argument.clone());
                    }
                    let predicate = self.elaborate(&predicate, constraint.span)?;
                    let predicate = self.source_instance(predicate, constraint.span)?;
                    self.state
                        .unify(predicate.kind, crate::constraint_kind(), constraint.span)?;
                    let mut head = predicate.ty;
                    let mut arguments = Vec::new();
                    while let Kind::App(function, argument) = head {
                        arguments.push(*argument);
                        head = *function;
                    }
                    let mut kind_arguments = Vec::new();
                    while let Kind::KindApplication(function, argument) = head {
                        kind_arguments.push(*argument);
                        head = *function;
                    }
                    if head != Kind::Named(constraint.class_id) {
                        return Err(malformed(
                            constraint.span,
                            "class predicate has a noncanonical application spine",
                        )
                        .context());
                    }
                    arguments.reverse();
                    kind_arguments.reverse();
                    constraint.arguments = arguments;
                    constraint.kind_arguments = kind_arguments;
                }
                let body = self.check_type_term(&body, span)?;
                (
                    Kind::Constrained {
                        constraints,
                        body: Box::new(body),
                    },
                    crate::type_kind(),
                )
            }
            Kind::RowEmpty => {
                let variable = self.state.fresh_with_kind(crate::type_kind());
                let Kind::Variable(id) = variable else {
                    unreachable!()
                };
                self.state.make_rigid(id);
                (
                    Kind::RowEmpty,
                    Kind::ForAll {
                        variable: id,
                        visible: false,
                        kind: Box::new(crate::type_kind()),
                        body: Box::new(Kind::row(variable)),
                    },
                )
            }
            Kind::RowExtend { label, field, tail } => {
                let field = self.elaborate(&field, span)?;
                let tail = self.elaborate(&tail, span)?;
                let tail = self.source_instance(tail, span)?;
                let kind = Kind::row(field.kind);
                self.state.unify(tail.kind, kind.clone(), span)?;
                (
                    Kind::RowExtend {
                        label,
                        field: Box::new(field.ty),
                        tail: Box::new(tail.ty),
                    },
                    self.state.resolve(kind),
                )
            }
        };
        Ok(KindedType { ty, kind })
    }

    pub(super) fn source_instance(
        &mut self,
        mut term: KindedType,
        span: TextRange,
    ) -> Result<KindedType, SemanticKindError> {
        if matches!(self.context, Context::Source { .. }) {
            term = self.state.instantiate_kind_arguments(term, span)?.ty;
        }
        Ok(term)
    }
}
