//! Symbolic proofs for source literal elaboration, before runtime literals exist.

use crate::{Evidence, EvidenceKind, Expr, ExprKind};
use psrs_hir::{Intrinsic, LocalId, SymbolId};
use std::{collections::HashMap, rc::Rc};
mod elaborate;
mod visit;
pub use elaborate::{LiteralError, elaborate};
#[cfg(test)]
mod tests;

/// Checked definitions available to literal elaboration. A producer must finish
/// semantic checking before its definitions are visible to another module.
pub trait Definitions {
    fn value(&self, symbol: SymbolId) -> Option<&Expr>;
    fn intrinsic(&self, symbol: SymbolId) -> Option<Intrinsic>;
    /// The resolved declaring identity of a designated source sign function.
    /// Identity authorizes a candidate; its actual selected implementation
    /// must still pass the symbolic proof below.
    fn is_sign_function(&self, symbol: SymbolId) -> bool;
}

/// Proves that a checked function occurrence is the designated source sign
/// function and that its selected dictionary implements integer negation.
/// Direct aliases preserve closure identity; a new wrapper lambda does not.
/// Unsupported terms or exhaustion of the bounded proof return no proof.
pub fn proves_integer_negation(
    function: &Expr,
    definitions: &impl Definitions,
    locals: &HashMap<LocalId, &Expr>,
) -> bool {
    let environment = Rc::new(
        locals
            .iter()
            .map(|(id, term)| (*id, Binding::Term(term)))
            .collect(),
    );
    let mut evaluator = Evaluator {
        definitions,
        remaining: 4096,
    };
    let Some(value) = evaluator.expression(function, &environment, None) else {
        return false;
    };
    evaluator.proves_negation(value)
}

fn known_value<'a>(
    expression: &'a Expr,
    definitions: &'a impl Definitions,
    locals: &HashMap<LocalId, &'a Expr>,
) -> Option<Value<'a>> {
    let environment = Rc::new(
        locals
            .iter()
            .map(|(id, value)| (*id, Binding::Term(value)))
            .collect(),
    );
    Evaluator {
        definitions,
        remaining: 4096,
    }
    .expression(expression, &environment, None)
}

type Environment<'a> = Rc<Vec<(LocalId, Binding<'a>)>>;

#[derive(Clone)]
enum Binding<'a> {
    Term(&'a Expr),
    Value(Value<'a>),
}

#[derive(Clone)]
enum Value<'a> {
    Integer(i32),
    SourceInteger(psrs_span::IntegerLiteral),
    Boolean(bool),
    Unit,
    Argument,
    Closure {
        binder: LocalId,
        body: &'a Expr,
        environment: Environment<'a>,
        origin: Option<SymbolId>,
    },
    Record(Vec<(&'a str, Value<'a>)>),
    Primitive(Intrinsic, Vec<Value<'a>>),
    Operation(Intrinsic, Vec<Value<'a>>),
}

struct Evaluator<'a, D> {
    definitions: &'a D,
    remaining: usize,
}

impl<'a, D: Definitions> Evaluator<'a, D> {
    fn expression(
        &mut self,
        expression: &'a Expr,
        environment: &Environment<'a>,
        origin: Option<SymbolId>,
    ) -> Option<Value<'a>> {
        psrs_span::with_sufficient_stack(|| self.expression_inner(expression, environment, origin))
    }

    fn expression_inner(
        &mut self,
        expression: &'a Expr,
        environment: &Environment<'a>,
        origin: Option<SymbolId>,
    ) -> Option<Value<'a>> {
        self.remaining = self.remaining.checked_sub(1)?;
        match &expression.kind {
            ExprKind::Integer(value) => Some(Value::Integer(*value)),
            ExprKind::SourceInteger(value) => Some(match value.to_i32() {
                Some(value) => Value::Integer(value),
                None => Value::SourceInteger(value.clone()),
            }),
            ExprKind::Boolean(value) => Some(Value::Boolean(*value)),
            ExprKind::Local(id) => match environment
                .iter()
                .rev()
                .find(|(local, _)| local == id)?
                .1
                .clone()
            {
                Binding::Value(value) => Some(value),
                Binding::Term(term) => self.expression(term, environment, None),
            },
            ExprKind::Global(symbol) => self.global(*symbol),
            ExprKind::Lambda { binder, body } => Some(Value::Closure {
                binder: binder.id,
                body,
                environment: environment.clone(),
                origin,
            }),
            ExprKind::Application(function, argument) => {
                let function = self.expression(function, environment, origin)?;
                let argument = self.expression(argument, environment, origin)?;
                self.apply(function, argument)
            }
            ExprKind::Record(fields) => Some(Value::Record(
                fields
                    .iter()
                    .map(|(name, value)| {
                        Some((name.as_str(), self.expression(value, environment, origin)?))
                    })
                    .collect::<Option<_>>()?,
            )),
            ExprKind::FieldAccess { expression, field } => {
                let record = self.expression(expression, environment, origin)?;
                Self::field(record, field)
            }
            ExprKind::Let { bindings, body } => {
                let mut locals = environment.as_ref().clone();
                for binding in bindings {
                    let value =
                        self.expression(&binding.value, &Rc::new(locals.clone()), origin)?;
                    locals.push((binding.binder.id, Binding::Value(value)));
                }
                self.expression(body, &Rc::new(locals), origin)
            }
            ExprKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let Value::Boolean(condition) = self.expression(condition, environment, origin)?
                else {
                    return None;
                };
                self.expression(
                    if condition { then_branch } else { else_branch },
                    environment,
                    origin,
                )
            }
            ExprKind::Evidence(evidence) => self.evidence(evidence, environment),
            // Casts, unknown foreign calls, recursive cells and other terms
            // grant no literal-sign proof. They retain their ordinary path.
            _ => None,
        }
    }

    fn global(&mut self, symbol: SymbolId) -> Option<Value<'a>> {
        if let Some(intrinsic) = self.definitions.intrinsic(symbol) {
            let descriptor = intrinsic.descriptor();
            if descriptor.arity == 0
                && (descriptor.effects.may_trap || descriptor.effects.may_write)
            {
                return None;
            }
            return Some(match intrinsic {
                Intrinsic::BoolTrue => Value::Boolean(true),
                Intrinsic::BoolFalse => Value::Boolean(false),
                Intrinsic::Unit => Value::Unit,
                _ if descriptor.arity == 0 => Value::Operation(intrinsic, Vec::new()),
                _ => Value::Primitive(intrinsic, Vec::new()),
            });
        }
        let expression = self.definitions.value(symbol)?;
        self.expression(expression, &Rc::new(Vec::new()), Some(symbol))
    }

    fn apply(&mut self, function: Value<'a>, argument: Value<'a>) -> Option<Value<'a>> {
        if let Value::SourceInteger(value) = argument {
            return self
                .proves_negation(function)
                .then(|| value.negated().to_i32())
                .flatten()
                .map(Value::Integer);
        }
        match function {
            Value::Closure {
                binder,
                body,
                environment,
                origin,
            } => {
                let mut environment = environment.as_ref().clone();
                environment.push((binder, Binding::Value(argument)));
                self.expression(body, &Rc::new(environment), origin)
            }
            Value::Primitive(intrinsic, mut arguments) => {
                arguments.push(argument);
                match arguments
                    .len()
                    .cmp(&usize::from(intrinsic.descriptor().arity))
                {
                    std::cmp::Ordering::Less => Some(Value::Primitive(intrinsic, arguments)),
                    std::cmp::Ordering::Equal => {
                        let effects = intrinsic.descriptor().effects;
                        (!effects.may_trap && !effects.may_write)
                            .then_some(Value::Operation(intrinsic, arguments))
                    }
                    std::cmp::Ordering::Greater => None,
                }
            }
            _ => None,
        }
    }

    fn proves_negation(&mut self, value: Value<'a>) -> bool {
        let designated = match &value {
            Value::Closure {
                origin: Some(origin),
                ..
            } => self.definitions.is_sign_function(*origin),
            Value::Primitive(Intrinsic::IntNeg, arguments) => arguments.is_empty(),
            _ => false,
        };
        if !designated {
            return false;
        }
        match self.apply(value, Value::Argument) {
            Some(Value::Operation(Intrinsic::IntNeg, arguments)) => {
                matches!(arguments.as_slice(), [Value::Argument])
            }
            Some(Value::Operation(Intrinsic::IntSub, arguments)) => {
                matches!(arguments.as_slice(), [Value::Integer(0), Value::Argument])
            }
            _ => false,
        }
    }

    fn field(record: Value<'a>, field: &str) -> Option<Value<'a>> {
        let Value::Record(fields) = record else {
            return None;
        };
        fields
            .into_iter()
            .find_map(|(name, value)| (name == field).then_some(value))
    }

    fn evidence(
        &mut self,
        evidence: &'a Evidence,
        environment: &Environment<'a>,
    ) -> Option<Value<'a>> {
        psrs_span::with_sufficient_stack(|| self.evidence_inner(evidence, environment))
    }

    fn evidence_inner(
        &mut self,
        evidence: &'a Evidence,
        environment: &Environment<'a>,
    ) -> Option<Value<'a>> {
        self.remaining = self.remaining.checked_sub(1)?;
        match &evidence.kind {
            EvidenceKind::DictionaryValue(value) => self.expression(value, environment, None),
            EvidenceKind::Given(id) => match environment
                .iter()
                .rev()
                .find(|(local, _)| local == id)?
                .1
                .clone()
            {
                Binding::Value(value) => Some(value),
                Binding::Term(term) => self.expression(term, environment, None),
            },
            EvidenceKind::Global(symbol) => self.global(*symbol),
            EvidenceKind::Instance {
                constructor,
                context,
                ..
            } => {
                let mut value = self.global(*constructor)?;
                for argument in context {
                    let argument = self.evidence(argument, environment)?;
                    value = self.apply(value, argument)?;
                }
                Some(value)
            }
            EvidenceKind::Superclass { parent, field } => {
                let parent = self.evidence(parent, environment)?;
                let thunk = Self::field(parent, field)?;
                self.apply(thunk, Value::Unit)
            }
            EvidenceKind::Coercible { .. } | EvidenceKind::Primitive { .. } => None,
        }
    }
}
