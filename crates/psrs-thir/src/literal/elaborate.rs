//! Discharges exact source literals after complete THIR semantic verification.
use super::{Definitions, Value, known_value, proves_integer_negation, visit};
use crate::{Evidence, EvidenceKind, Expr, ExprKind, Module, Type, TypeConstructor};
use psrs_hir::{ExternalKind, Intrinsic, LocalId, ModuleId, SymbolId};
use psrs_span::TextRange;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

#[derive(Clone, Debug)]
pub struct LiteralError {
    pub span: TextRange,
    pub message: String,
    pub out_of_range: bool,
}

/// Verifies all source terms, normalizes source literal contexts, and rejects
/// every remaining unrepresentable value before Core or global pruning.
pub fn elaborate(
    mut module: Module,
    checked: &HashMap<ModuleId, Arc<Module>>,
) -> Result<Module, Vec<LiteralError>> {
    verify(&module)?;
    let mut wide = false;
    for declaration in &mut module.declarations {
        visit::walk(&mut declaration.value, &mut |expression| {
            wide |= matches!(&expression.kind, ExprKind::SourceInteger(value) if value.to_i32().is_none());
        });
    }
    // Ordinary modules need no term copies or scope environments. Their exact
    // literals only need the checked conversion below.
    if wide {
        let definitions = Terms::new(&module, checked);
        let declarations = module
            .declarations
            .iter()
            .map(|declaration| crate::Declaration {
                value: normalize(&declaration.value, &definitions, &HashMap::new()),
                symbol: declaration.symbol,
                name: declaration.name.clone(),
                name_span: declaration.name_span,
                quantified: declaration.quantified.clone(),
                ty: declaration.ty,
                span: declaration.span,
            })
            .collect();
        module.declarations = declarations;
    }
    let mut errors = Vec::new();
    for declaration in &mut module.declarations {
        visit::walk(&mut declaration.value, &mut |expression| {
            if let ExprKind::SourceInteger(value) = &expression.kind {
                if let Some(value) = value.to_i32() {
                    expression.kind = ExprKind::Integer(value);
                } else {
                    errors.push(LiteralError {
                        span: expression.span,
                        out_of_range: true,
                        message: format!(
                            "integer literal `{value}` is outside the signed 32-bit range"
                        ),
                    });
                }
            }
        });
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    verify(&module)?;
    Ok(module)
}

fn verify(module: &Module) -> Result<(), Vec<LiteralError>> {
    module.verify().map_err(|errors| {
        errors
            .into_iter()
            .map(|error| LiteralError {
                span: error.span,
                message: format!("invalid THIR: {}", error.message),
                out_of_range: false,
            })
            .collect()
    })
}

struct Terms<'a> {
    current: &'a Module,
    checked: &'a HashMap<ModuleId, Arc<Module>>,
    intrinsics: HashMap<SymbolId, Intrinsic>,
    signs: HashSet<SymbolId>,
}

impl<'a> Terms<'a> {
    fn new(current: &'a Module, checked: &'a HashMap<ModuleId, Arc<Module>>) -> Self {
        let modules = || std::iter::once(current).chain(checked.values().map(Arc::as_ref));
        let intrinsics = modules()
            .flat_map(|module| &module.externals)
            .filter_map(|external| match external.kind {
                ExternalKind::Intrinsic(intrinsic) | ExternalKind::Primitive(intrinsic) => {
                    // Explicit primitive bindings still carry their original
                    // source-wide P8 conformance obligations, even when this
                    // pass erases a use. Their tables and checked signatures
                    // remain unchanged; ABI validation is not duplicated here.
                    Some((external.symbol, intrinsic))
                }
                _ => None,
            })
            .collect();
        // This pins the designated literal constructor to its declaring value.
        // The checked implementation and selected dictionary must separately
        // prove negation. An unrelated or modified same-name body gains no fact.
        let signs = modules()
            .filter(|module| module.name == "Data.Ring")
            .flat_map(|module| &module.declarations)
            .filter(|declaration| declaration.name == "negate")
            .map(|declaration| declaration.symbol)
            .collect();
        Self {
            current,
            checked,
            intrinsics,
            signs,
        }
    }
}

impl Definitions for Terms<'_> {
    fn value(&self, symbol: SymbolId) -> Option<&Expr> {
        let module = if symbol.module == self.current.id {
            self.current
        } else {
            self.checked.get(&symbol.module)?.as_ref()
        };
        module
            .declarations
            .iter()
            .find(|declaration| declaration.symbol == symbol)
            .map(|declaration| &declaration.value)
    }
    fn intrinsic(&self, symbol: SymbolId) -> Option<Intrinsic> {
        self.intrinsics.get(&symbol).copied()
    }
    fn is_sign_function(&self, symbol: SymbolId) -> bool {
        self.signs.contains(&symbol)
    }
}

fn normalize<'a>(
    expression: &'a Expr,
    definitions: &Terms<'_>,
    locals: &HashMap<LocalId, &'a Expr>,
) -> Expr {
    psrs_span::with_sufficient_stack(|| normalize_inner(expression, definitions, locals))
}

fn normalize_inner<'a>(
    expression: &'a Expr,
    definitions: &Terms<'_>,
    locals: &HashMap<LocalId, &'a Expr>,
) -> Expr {
    let kind = match &expression.kind {
        ExprKind::Application(function, argument) => {
            let function = normalize(function, definitions, locals);
            let argument = normalize(argument, definitions, locals);
            let integer_result = crate::arrow_parts(&definitions.current.types, function.ty)
                .is_some_and(|(parameter, result)| {
                    [parameter, result].iter().all(|id| {
                        matches!(
                            definitions.current.types.get(id.0 as usize),
                            Some(Type::Constructor(TypeConstructor::Int))
                        )
                    })
                });
            let literal = match &argument.kind {
                ExprKind::SourceInteger(value) => Some(value.clone()),
                ExprKind::Local(_) => match known_value(&argument, definitions, locals) {
                    Some(Value::SourceInteger(value)) => Some(value),
                    _ => None,
                },
                _ => None,
            };
            if integer_result
                && let Some(value) = literal
                && value.to_i32().is_none()
                && let Some(negated) = value.negated().to_i32()
                && proves_integer_negation(&function, definitions, locals)
            {
                ExprKind::Integer(negated)
            } else {
                ExprKind::Application(Box::new(function), Box::new(argument))
            }
        }
        ExprKind::If {
            condition,
            then_branch,
            else_branch,
        } => {
            let condition = normalize(condition, definitions, locals);
            if let Some(Value::Boolean(value)) = known_value(&condition, definitions, locals) {
                ExprKind::Let {
                    bindings: Vec::new(),
                    body: Box::new(normalize(
                        if value { then_branch } else { else_branch },
                        definitions,
                        locals,
                    )),
                }
            } else {
                ExprKind::If {
                    condition: Box::new(condition),
                    then_branch: Box::new(normalize(then_branch, definitions, locals)),
                    else_branch: Box::new(normalize(else_branch, definitions, locals)),
                }
            }
        }
        ExprKind::Let { bindings, body } => {
            let mut scope = locals.clone();
            for binding in bindings {
                scope.insert(binding.binder.id, &binding.value);
            }
            let mut bindings = bindings
                .iter()
                .map(|binding| crate::Binding {
                    value: normalize(&binding.value, definitions, &scope),
                    binder: binding.binder.clone(),
                    quantified: binding.quantified.clone(),
                    span: binding.span,
                })
                .collect::<Vec<_>>();
            let body = normalize(body, definitions, &scope);
            let dependencies = bindings
                .iter()
                .map(|binding| (binding.binder.id, crate::free_locals(&binding.value)))
                .collect::<HashMap<_, _>>();
            let mut pending = crate::free_locals(&body).into_iter().collect::<Vec<_>>();
            pending.extend(
                bindings
                    .iter()
                    .filter(|binding| !discardable(&binding.value, definitions, &scope))
                    .map(|binding| binding.binder.id),
            );
            let mut needed = HashSet::new();
            while let Some(id) = pending.pop() {
                if needed.insert(id)
                    && let Some(uses) = dependencies.get(&id)
                {
                    pending.extend(uses.iter().copied());
                }
            }
            bindings.retain(|binding| needed.contains(&binding.binder.id));
            ExprKind::Let {
                bindings,
                body: Box::new(body),
            }
        }
        ExprKind::Lambda { binder, body } => {
            let mut scope = locals.clone();
            scope.remove(&binder.id);
            ExprKind::Lambda {
                binder: binder.clone(),
                body: Box::new(normalize(body, definitions, &scope)),
            }
        }
        ExprKind::Case {
            scrutinee,
            branches,
        } => ExprKind::Case {
            scrutinee: Box::new(normalize(scrutinee, definitions, locals)),
            branches: branches
                .iter()
                .map(|branch| {
                    let mut scope = locals.clone();
                    let mut bound = HashSet::new();
                    crate::scope::free_locals::pattern_binders(&branch.pattern, &mut bound);
                    for id in bound {
                        scope.remove(&id);
                    }
                    crate::CaseBranch {
                        value: normalize(&branch.value, definitions, &scope),
                        pattern: branch.pattern.clone(),
                        span: branch.span,
                        coverage: branch.coverage,
                    }
                })
                .collect(),
        },
        ExprKind::Array(values) => ExprKind::Array(
            values
                .iter()
                .map(|value| normalize(value, definitions, locals))
                .collect(),
        ),
        ExprKind::Record(fields) => ExprKind::Record(
            fields
                .iter()
                .map(|(name, value)| (name.clone(), normalize(value, definitions, locals)))
                .collect(),
        ),
        ExprKind::RecordUpdate { expression, fields } => ExprKind::RecordUpdate {
            expression: Box::new(normalize(expression, definitions, locals)),
            fields: fields
                .iter()
                .map(|(name, value)| (name.clone(), normalize(value, definitions, locals)))
                .collect(),
        },
        ExprKind::FieldAccess { expression, field } => ExprKind::FieldAccess {
            expression: Box::new(normalize(expression, definitions, locals)),
            field: field.clone(),
        },
        ExprKind::Evidence(evidence) => {
            ExprKind::Evidence(normalize_evidence(evidence, definitions, locals))
        }
        ExprKind::Coerce {
            value,
            evidence,
            source_type,
            target_type,
        } => ExprKind::Coerce {
            value: Box::new(normalize(value, definitions, locals)),
            evidence: normalize_evidence(evidence, definitions, locals),
            source_type: *source_type,
            target_type: *target_type,
        },
        ExprKind::UnsafeCoerce {
            value,
            source_type,
            target_type,
            origin,
        } => ExprKind::UnsafeCoerce {
            value: Box::new(normalize(value, definitions, locals)),
            source_type: *source_type,
            target_type: *target_type,
            origin: *origin,
        },
        kind @ (ExprKind::Local(_)
        | ExprKind::Global(_)
        | ExprKind::Integer(_)
        | ExprKind::SourceInteger(_)
        | ExprKind::Number(_)
        | ExprKind::Boolean(_)
        | ExprKind::String(_)
        | ExprKind::Char(_)
        | ExprKind::Trap) => kind.clone(),
    };
    Expr {
        kind,
        ty: expression.ty,
        span: expression.span,
    }
}

fn discardable(
    expression: &Expr,
    definitions: &Terms<'_>,
    locals: &HashMap<LocalId, &Expr>,
) -> bool {
    psrs_span::with_sufficient_stack(|| match &expression.kind {
        ExprKind::Integer(_)
        | ExprKind::SourceInteger(_)
        | ExprKind::Number(_)
        | ExprKind::Boolean(_)
        | ExprKind::String(_)
        | ExprKind::Char(_)
        | ExprKind::Lambda { .. } => true,
        ExprKind::Array(values) => values
            .iter()
            .all(|value| discardable(value, definitions, locals)),
        ExprKind::Record(fields) => fields
            .iter()
            .all(|(_, value)| discardable(value, definitions, locals)),
        ExprKind::Local(_) | ExprKind::Global(_) => {
            known_value(expression, definitions, locals).is_some()
        }
        _ => false,
    })
}

fn normalize_evidence<'a>(
    evidence: &'a Evidence,
    definitions: &Terms<'_>,
    locals: &HashMap<LocalId, &'a Expr>,
) -> Evidence {
    psrs_span::with_sufficient_stack(|| {
        let kind = match &evidence.kind {
            EvidenceKind::DictionaryValue(value) => {
                EvidenceKind::DictionaryValue(Box::new(normalize(value, definitions, locals)))
            }
            EvidenceKind::Superclass { parent, field } => EvidenceKind::Superclass {
                parent: Box::new(normalize_evidence(parent, definitions, locals)),
                field: field.clone(),
            },
            EvidenceKind::Instance {
                constructor,
                constructor_type,
                context,
            } => EvidenceKind::Instance {
                constructor: *constructor,
                constructor_type: *constructor_type,
                context: context
                    .iter()
                    .map(|value| normalize_evidence(value, definitions, locals))
                    .collect(),
            },
            kind @ (EvidenceKind::Given(_)
            | EvidenceKind::Global(_)
            | EvidenceKind::Coercible { .. }
            | EvidenceKind::Primitive { .. }) => kind.clone(),
        };
        Evidence {
            kind,
            class_id: evidence.class_id,
            ty: evidence.ty,
            span: evidence.span,
        }
    })
}
