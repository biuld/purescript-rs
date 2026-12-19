//! The kind owner inference reads through.
//!
//! Every type unknown carries a kind, and binding one maintains it. This module
//! owns that: `kind_of_type` is the one way the kind of a resolved inference
//! type is read, `denote_kind` is the one way a type expression is read as a
//! kind, `primitive_kind` is the one primitive table, and `unify_kind` is the
//! one equation solver. A coercion, a row tail, an ordinary binding, and a
//! `forall` binder's annotation all reach the same substitution, so a kind that
//! is accepted in one position cannot be rejected in another.
//!
//! The recorded kinds live in [`InferState`](super::state::InferState) next to
//! the type substitutions they belong to, so `speculate` rolls them back with
//! the bindings that produced them.

use super::*;
use psrs_kind::{KINDS_DO_NOT_UNIFY, KindScheme, KindScope};

/// What the kinds of a coercion pair say. This is the one trial the `Coercible`
/// rule has for a pair's kind equation: both kinds are read through
/// [`Checker::kind_of_type`] and the equation is solved through the one kind
/// substitution speculatively, so a verdict leaves no binding behind for a
/// later step to read.
pub(in crate::typecheck) enum CoercionKinds {
    /// Both kinds are known and the equation solves.
    Compatible,
    /// Both kinds are known and the equation has no solution. Official solving
    /// reports a pair's kinds exactly here: `Entailment/Coercible.hs` unifies
    /// a picked-up constraint's argument kinds before refusing it. `error` is
    /// the diagnosis the shared solver produced, re-reported by the `Coercible`
    /// rule in the terms it owes the suite.
    Mismatch(psrs_kind::KindError),
    /// The equation could not be posed. A kind that is not derivable is the
    /// kind pass's diagnostic — a scheme the program never checked decides
    /// nothing about a conversion — and a solver rejection on any ground other
    /// than a plain conflict is not this trial's verdict.
    Undetermined,
}

impl Checker {
    /// Allocates a fresh kind variable from the one kind solver.
    pub(in crate::typecheck) fn fresh_kind(&mut self) -> Kind {
        self.state.kinds.fresh_with_kind(psrs_kind::type_kind())
    }

    /// The kind recorded for an inference type variable. A variable that has no
    /// recorded kind gets a fresh one, so every unknown carries a kind even
    /// when the declaration that would have recorded one is missing.
    pub(in crate::typecheck) fn kind_of_variable(&mut self, variable: u32) -> Kind {
        if let Some(kind) = self.recorded_kind(variable) {
            return kind;
        }
        let kind = self.fresh_kind();
        self.record_variable_kind(variable, kind.clone());
        kind
    }

    /// The kind recorded for an inference type variable, if it has one. A fresh
    /// unknown always does, so this only answers for a variable that reached
    /// inference from somewhere else.
    pub(in crate::typecheck) fn recorded_kind(&self, variable: u32) -> Option<Kind> {
        self.state.variable_kinds.get(&variable).cloned()
    }

    /// Records the kind of an inference type variable. This is the only writer
    /// of the table: a fresh unknown, a `forall` binder, a constructor
    /// parameter, and a quantified variable's fresh instance all record through
    /// it, so the kind of one variable is established the same way wherever it
    /// came from.
    pub(in crate::typecheck) fn record_variable_kind(&mut self, variable: u32, kind: Kind) {
        self.state.variable_kinds.insert(variable, kind);
    }

    /// Reads a type expression as the kind it denotes.
    ///
    /// This is a thin owner over [`psrs_kind::denote_kind`]: the type checker
    /// keeps no second denotation and no private primitive table. A form the
    /// kind language does not define — an unlowered type operator chain — is
    /// reported against its own range and answered with a fresh kind variable,
    /// so elaboration continues and the diagnostic is not lost.
    pub(in crate::typecheck) fn kind_from_hir(
        &mut self,
        ty: &hir::Type,
        bound: &HashMap<String, Kind>,
    ) -> Kind {
        let state = &mut self.state.kinds;
        let mut scope = KindScope::with_bindings(state, bound.clone());
        match psrs_kind::denote_kind(ty, &mut scope, &self.env.checked_kinds) {
            Ok(kind) => kind,
            Err(error) => {
                self.state
                    .errors
                    .push(TypeCheckError::from_kind_denotation(error));
                self.fresh_kind()
            }
        }
    }

    /// The kinds a type constructor's parameters have, one per parameter.
    ///
    /// The scheme comes from the checked kind environment, so an imported
    /// declaration's parameter kinds are the ones its declaring module checked.
    /// A constructor the program produced no scheme for gets fresh kinds: the
    /// missing scheme is the kind pass's diagnostic to report, and inference
    /// must not reject the module a second time for it.
    pub(in crate::typecheck) fn type_argument_kinds(
        &mut self,
        id: hir::TypeId,
        arity: usize,
        span: TextRange,
    ) -> Vec<Kind> {
        let Some(scheme) = self.env.checked_kinds.kind_scheme(id).cloned() else {
            return (0..arity).map(|_| self.fresh_kind()).collect();
        };
        let kind = self.instantiate_kind_scheme(&scheme, span);
        let mut arguments = Vec::with_capacity(arity);
        let mut current = kind;
        while let Kind::Function(argument, result) = current {
            arguments.push(*argument);
            current = *result;
        }
        while arguments.len() < arity {
            arguments.push(self.fresh_kind());
        }
        arguments.truncate(arity);
        arguments
    }

    /// Imports a checked kind through the kind owner's lexical closure. Raw
    /// producer ids must never be read as cells in this consumer's solver.
    pub(in crate::typecheck) fn instantiate_kind_scheme(
        &mut self,
        scheme: &KindScheme,
        span: TextRange,
    ) -> Kind {
        match self.state.kinds.instantiate_scheme(scheme) {
            Ok(instance) => instance.kind,
            Err(psrs_kind::UnquantifiedKindVariable(variable)) => {
                self.state.errors.push(TypeCheckError::new(
                    TypeCheckErrorKind::InvalidHir,
                    span,
                    format!("checked kind scheme lacks quantification for variable {variable}"),
                ));
                self.fresh_kind()
            }
        }
    }

    /// Instantiates a leading quantified kind with fresh kind variables.
    ///
    /// This is the type-checker side of the kind pass's
    /// `instantiate_quantified_kind`: a leading `forall` is a parameter of the
    /// kind and is replaced, not skolemized. A `forall` under an arrow stays.
    /// Visible type application uses it so `identityCheck @Id` checks `Id`'s
    /// instantiated kind against `forall a. a -> a`.
    pub(in crate::typecheck) fn instantiate_leading_kind_quantifiers(
        &mut self,
        mut kind: Kind,
    ) -> Kind {
        loop {
            kind = self.state.kinds.resolve(kind);
            let Kind::ForAll { variable, body, .. } = kind else {
                return kind;
            };
            let fresh = self.fresh_kind();
            kind = psrs_kind::substitute(&body, &HashMap::from([(variable, fresh)]));
        }
    }

    /// Solves the kinds an elaborated signature forces onto its binders.
    ///
    /// Elaboration records a fresh kind for each `forall` variable. An
    /// application in the body, such as `TProxy a` next to `data TProxy (t ::
    /// Type)`, binds that kind. Instantiation reads the binding back through
    /// the kind substitution, so a later use cannot give the variable a
    /// different kind.
    pub(in crate::typecheck) fn note_elaborated_kinds(
        &mut self,
        constraints: &[ClassConstraint],
        body: &InferType,
        span: TextRange,
    ) {
        for constraint in constraints {
            self.note_constraint_kinds(constraint);
        }
        let _ = self.kind_of_type(body, span);
    }

    /// Retain the parameter kinds imposed by the checked class scheme, even
    /// when no runtime dictionary member mentions those parameters.
    pub(in crate::typecheck) fn note_constraint_kinds(&mut self, constraint: &ClassConstraint) {
        let predicate = constraint.arguments.iter().cloned().fold(
            InferType::Constructor(TypeConstructor::User(constraint.class_id)),
            |head, argument| InferType::Application(Box::new(head), Box::new(argument)),
        );
        let _ = self.kind_of_type(&predicate, constraint.span);
    }

    /// The kind of a resolved inference type, read through the one kind
    /// substitution.
    ///
    /// `span` is the range of the operation that reached this type:
    /// `InferType` carries no ranges of its own, so the same convention the row
    /// normalizer uses applies. `None` means the type names something the
    /// program produced no checked kind for; that absence is the kind pass's
    /// diagnostic, and a caller here treats it as "no kind constraint to
    /// enforce" rather than inventing one.
    pub(in crate::typecheck) fn kind_of_type(
        &mut self,
        ty: &InferType,
        span: TextRange,
    ) -> Option<Kind> {
        let ty = self.resolve_type(ty.clone());
        Some(match ty {
            InferType::Variable(variable) => self.kind_of_variable(variable),
            InferType::Constructor(constructor) => self.kind_of_constructor(&constructor, span)?,
            InferType::Application(function, argument) => {
                // Applying a type constructor consumes an argument and produces a
                // result, so the head's kind is an arrow. A head whose kind is
                // not an arrow is a kind error at this application, and the
                // smallest offending node is the application itself.
                let function_kind = self.kind_of_type(&function, span)?;
                let argument_kind = self.kind_of_type(&argument, span)?;
                let result_kind = self.fresh_kind();
                let arrow = Kind::Function(Box::new(argument_kind), Box::new(result_kind.clone()));
                let applied = self.unify_kind(function_kind, arrow, span);
                if !applied {
                    return None;
                }
                self.state.kinds.resolve(result_kind)
            }
            // A `forall` or a constraint denotes the kind of its body: the
            // binder introduces a variable the body names, and the constraint is
            // discharged into a dictionary arrow before the body is reached.
            InferType::ForAll { body, .. } => self.kind_of_type(&body, span)?,
            InferType::Constrained { constraints, body } => {
                for constraint in &constraints {
                    self.note_constraint_kinds(constraint);
                }
                self.kind_of_type(&body, span)?
            }
            // The empty row is polymorphic in its element kind. The enclosing
            // row extension, record constructor, or class argument constrains
            // this fresh kind through the same kind unifier as any other row.
            InferType::RowEmpty => Kind::row(self.fresh_kind()),
            // A row's entries have the kind its tail admits, so the entry's kind
            // is unified with the row's element kind and the row itself has kind
            // `Row k`.
            InferType::RowExtend { ty, tail, .. } => {
                let element = self.fresh_kind();
                let row = Kind::row(element.clone());
                let field_kind = self.kind_of_type(&ty, span)?;
                let tail_kind = self.kind_of_type(&tail, span)?;
                if !self.unify_kind(element, field_kind, span) {
                    return None;
                }
                if !self.unify_kind(row.clone(), tail_kind, span) {
                    return None;
                }
                self.state.kinds.resolve(row)
            }
            InferType::TypeLevelString(_) => Kind::Builtin(hir::BuiltinType::Symbol),
            InferType::TypeLevelInt(_) => Kind::Builtin(hir::BuiltinType::Int),
        })
    }

    fn kind_of_constructor(
        &mut self,
        constructor: &TypeConstructor,
        span: TextRange,
    ) -> Option<Kind> {
        // A user constructor's kind is the scheme its declaring module checked,
        // never one rebuilt from surface syntax.
        let TypeConstructor::User(id) = constructor else {
            return Some(psrs_kind::primitive_kind(primitive_builtin(constructor)));
        };
        let scheme = self.env.checked_kinds.kind_scheme(*id)?.clone();
        Some(self.instantiate_kind_scheme(&scheme, span))
    }

    /// Solves a kind equation through the one kind substitution, reporting
    /// `KindsDoNotUnify` at `span` when the two kinds have no common solution.
    ///
    /// This is the only way inference solves a kind equation.
    pub(in crate::typecheck) fn unify_kind(
        &mut self,
        left: Kind,
        right: Kind,
        span: TextRange,
    ) -> bool {
        match psrs_kind::unify_kind(&mut self.state.kinds, left, right, span) {
            Ok(()) => true,
            Err(error) => {
                self.report_kind_error(&error);
                false
            }
        }
    }

    /// Reads a coercion pair's kinds and classifies what they say as a trial.
    /// See [`CoercionKinds`] for the verdicts.
    pub(super) fn coercion_kinds_trial(
        &mut self,
        source: &InferType,
        target: &InferType,
        span: TextRange,
    ) -> CoercionKinds {
        self.speculate(|checker| {
            let source = checker.kind_of_type(source, span)?;
            let target = checker.kind_of_type(target, span)?;
            match psrs_kind::unify_kind(&mut checker.state.kinds, source, target, span) {
                Ok(()) => Some(CoercionKinds::Compatible),
                Err(error) => match error.code {
                    KINDS_DO_NOT_UNIFY => Some(CoercionKinds::Mismatch(error)),
                    _ => Some(CoercionKinds::Undetermined),
                },
            }
        })
        .unwrap_or(CoercionKinds::Undetermined)
    }

    fn report_kind_error(&mut self, error: &psrs_kind::KindError) {
        let kind = if error.code == KINDS_DO_NOT_UNIFY {
            TypeCheckErrorKind::KindsDoNotUnify
        } else {
            TypeCheckErrorKind::KindSolver(*error)
        };
        self.state
            .errors
            .push(TypeCheckError::new(kind, error.span, error.message));
    }
}

/// The primitive a primitive type constructor denotes. `User` has no primitive:
/// its kind is the checked scheme, which the caller reads from the environment.
fn primitive_builtin(constructor: &TypeConstructor) -> hir::BuiltinType {
    match constructor {
        TypeConstructor::Function => hir::BuiltinType::Function,
        TypeConstructor::Record => hir::BuiltinType::Record,
        TypeConstructor::Row => hir::BuiltinType::Row,
        TypeConstructor::Array => hir::BuiltinType::Array,
        TypeConstructor::Int => hir::BuiltinType::Int,
        TypeConstructor::Number => hir::BuiltinType::Number,
        TypeConstructor::Boolean => hir::BuiltinType::Boolean,
        TypeConstructor::String => hir::BuiltinType::String,
        TypeConstructor::Char => hir::BuiltinType::Char,
        TypeConstructor::Unit => hir::BuiltinType::Unit,
        // `Type`, `Constraint`, and `Symbol` are the primitive kinds, and each
        // has kind `Type`, so a type position naming one has an ordinary kind.
        TypeConstructor::Type => hir::BuiltinType::Type,
        TypeConstructor::Constraint => hir::BuiltinType::Constraint,
        TypeConstructor::Symbol => hir::BuiltinType::Symbol,
        TypeConstructor::User(_) => {
            unreachable!("a user constructor's kind is its checked scheme")
        }
    }
}
