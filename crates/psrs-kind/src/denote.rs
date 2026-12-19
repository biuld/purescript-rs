//! The one translation from a type expression to a kind.

use crate::kind::{Kind, flatten_spine};
use crate::solve::KindState;
use psrs_hir::{self as hir, BuiltinType, TypeKind};
use std::collections::HashMap;

/// A malformed input to kind denotation. Callers retain this diagnostic before
/// continuing inference; a recovery unknown does not establish a checked kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KindDenotationError {
    pub code: &'static str,
    pub span: psrs_span::TextRange,
    pub message: &'static str,
}

impl KindDenotationError {
    fn from_solver(error: crate::KindError) -> Self {
        Self {
            code: error.code,
            span: error.span,
            message: error.message,
        }
    }
    /// Source-language codes are distinct from internal shape and implementation
    /// failures. Consumers keep the complete cause even when no purs code exists.
    pub fn official_error_code(self) -> Option<&'static str> {
        match self.code {
            "CycleInTypeSynonym" | "PartiallyAppliedSynonym" => Some(self.code),
            _ => None,
        }
    }
}

/// The type values bound by name while one kind expression is read, together with the
/// solver that allocates a kind for whatever the expression leaves
/// undetermined.
///
/// A binder's value is bound for the rest of the expression it introduces, which
/// is how a `forall` binder and a declaration's own parameters reach the kinds
/// their body is read at.
pub struct KindScope<'a> {
    bound: HashMap<String, Kind>,
    state: &'a mut KindState,
}

impl<'a> KindScope<'a> {
    /// Starts a scope over `state` with the given binders already in scope.
    pub fn with_bindings(state: &'a mut KindState, bound: HashMap<String, Kind>) -> Self {
        Self { bound, state }
    }

    /// Starts a scope over `state` with no binder in scope.
    pub fn new(state: &'a mut KindState) -> Self {
        Self::with_bindings(state, HashMap::new())
    }

    /// Binds `name` to its type value for the rest of the expression.
    pub fn bind(&mut self, name: String, value: Kind) {
        self.bound.insert(name, value);
    }

    /// The type value currently bound to `name`, if the name is in scope.
    pub fn lookup(&self, name: &str) -> Option<Kind> {
        self.bound.get(name).cloned()
    }

    /// Allocates a fresh kind variable.
    pub fn fresh(&mut self) -> Kind {
        self.state.fresh_with_kind(crate::type_kind())
    }

    /// The solver this scope allocates from, so a caller that binds a rigid
    /// `forall` binder does it through the same state.
    pub fn state(&mut self) -> &mut KindState {
        self.state
    }

    /// The binders currently in scope, for a caller that needs to restore them
    /// after leaving a nested binder.
    pub fn bindings(&self) -> &HashMap<String, Kind> {
        &self.bound
    }

    /// Restores the binders in scope, undoing the bindings a nested binder made.
    pub fn restore(&mut self, bound: HashMap<String, Kind>) {
        self.bound = bound;
    }

    /// Takes the binders in scope, leaving the scope empty.
    pub fn into_bindings(self) -> HashMap<String, Kind> {
        self.bound
    }
}

/// Reads a resolved type expression as the kind it denotes.
///
/// This is the only translation from a type expression to a kind. A primitive
/// constructor denotes itself, a user declaration denotes its resolved identity,
/// and an application, an arrow, a `forall`, and a literal all follow the same
/// spine. Literal values remain distinct from the constructors of their sorts.
/// Malformed inputs return a diagnostic; lexical bindings are restored even
/// when a nested quantified expression fails. Allocated identities remain fresh.
pub fn denote_kind(
    ty: &hir::Type,
    scope: &mut KindScope<'_>,
    environment: &crate::CheckedKindEnv,
) -> Result<Kind, KindDenotationError> {
    denote_kind_with_synonyms(ty, scope, &environment.synonyms)
}

pub(crate) fn denote_kind_with_synonyms(
    ty: &hir::Type,
    scope: &mut KindScope<'_>,
    synonyms: &crate::check::synonyms::SynonymMap,
) -> Result<Kind, KindDenotationError> {
    use crate::check::synonyms::{ExpansionError, try_expand};
    let expanded = try_expand(ty, synonyms).map_err(|error| {
        let (code, message) = match error {
            ExpansionError::Cycle(_) => (
                "CycleInTypeSynonym",
                "cyclic type synonym in a kind expression",
            ),
            ExpansionError::Limit => (
                "UnsupportedType",
                "type synonym expansion exceeded its checked limit",
            ),
            _ => (
                "InvalidHir",
                "type synonym definition is missing or malformed",
            ),
        };
        KindDenotationError {
            code,
            span: ty.span,
            message,
        }
    })?;
    if crate::check::synonyms::remaining_partial_applications(&expanded, synonyms) != 0 {
        return Err(KindDenotationError {
            code: crate::check::PARTIALLY_APPLIED_SYNONYM,
            span: ty.span,
            message: "a type synonym must be fully applied",
        });
    }
    denote_normalized_kind(&expanded, scope)
}

fn denote_normalized_kind(
    ty: &hir::Type,
    scope: &mut KindScope<'_>,
) -> Result<Kind, KindDenotationError> {
    Ok(match &ty.kind {
        TypeKind::Wildcard | TypeKind::Hole(_) => scope.fresh(),
        TypeKind::Variable(name) => scope.lookup(name).unwrap_or_else(|| scope.fresh()),
        // An ascription checks a value's sort without changing that value.
        // Returning the annotation here would replace `Int :: Type` by Type
        // and discard nominal constructors inside ascribed applications.
        TypeKind::Kinded { expression, .. } => denote_normalized_kind(expression, scope)?,
        TypeKind::Constructor(builtin) => Kind::Builtin(*builtin),
        TypeKind::Named(id) | TypeKind::Opaque(id) => Kind::Named(*id),
        TypeKind::Application(..) => {
            let (head, arguments) = flatten_spine(ty);
            let mut kind = denote_normalized_kind(head, scope)?;
            for argument in arguments {
                kind = Kind::app(kind, denote_normalized_kind(argument, scope)?);
            }
            kind
        }
        TypeKind::OperatorChain { .. } => {
            return Err(KindDenotationError {
                code: crate::check::UNLOWERED_TYPE_OPERATOR,
                span: ty.span,
                message: "type operator chain reached kind denotation before P4",
            });
        }
        TypeKind::Function { parameter, result } => Kind::Function(
            Box::new(denote_normalized_kind(parameter, scope)?),
            Box::new(denote_normalized_kind(result, scope)?),
        ),
        TypeKind::Forall { variables, body } => {
            // A binder in a kind is a variable. Its annotation is the kind of
            // that variable, not a type the variable is replaced by, so
            // `forall k. k -> Type` stays quantified instead of collapsing to
            // `Type -> Type`.
            let saved = scope.bindings().clone();
            let checkpoint = scope.state().begin_scope();
            let result = (|| {
                let mut quantified = Vec::with_capacity(variables.len());
                for variable in variables {
                    let sort = match &variable.kind {
                        Some(annotation) => denote_normalized_kind(annotation, scope)?,
                        None => scope.fresh(),
                    };
                    let Kind::Variable(id) = scope.state().fresh_with_kind(sort.clone()) else {
                        unreachable!("a fresh kind is a variable")
                    };
                    scope.state().make_rigid(id);
                    scope.bind(variable.name.clone(), Kind::Variable(id));
                    quantified.push((id, sort, variable.visible));
                }
                let mut kind = denote_normalized_kind(body, scope)?;
                for (id, sort, visible) in quantified.into_iter().rev() {
                    kind = Kind::ForAll {
                        variable: id,
                        visible,
                        kind: Box::new(sort),
                        body: Box::new(kind),
                    };
                }
                Ok(kind)
            })();
            scope.restore(saved);
            match result {
                Ok(kind) => scope
                    .state()
                    .finish_scope(checkpoint, &[kind], ty.span)
                    .map_err(KindDenotationError::from_solver)?
                    .pop()
                    .expect("one quantified kind exported"),
                Err(error) => {
                    scope
                        .state()
                        .abort_scope(checkpoint, ty.span)
                        .map_err(KindDenotationError::from_solver)?;
                    return Err(error);
                }
            }
        }
        TypeKind::Constrained { body, .. } => denote_normalized_kind(body, scope)?,
        // A row literal is that row. A record literal is `Record` applied to
        // it. Collapsing either one to `Row Type` makes `{a :: Int | r}` and
        // `{b :: Int | r}` the same kind.
        TypeKind::Row { fields, tail } => denote_row(fields, tail.as_deref(), scope)?,
        TypeKind::Record { fields, tail } => Kind::app(
            Kind::Builtin(BuiltinType::Record),
            denote_row(fields, tail.as_deref(), scope)?,
        ),
        TypeKind::Integer(value) => Kind::IntegerLiteral(
            psrs_span::IntegerLiteral::parse(value).ok_or(KindDenotationError {
                code: "InvalidHir",
                span: ty.span,
                message: "invalid mathematical integer in a kind expression",
            })?,
        ),
        TypeKind::String(value) => Kind::SymbolLiteral(value.clone()),
    })
}

/// The row a row or record literal denotes, labels sorted, fields read as kinds.
fn denote_row(
    fields: &[hir::TypeField],
    tail: Option<&hir::Type>,
    scope: &mut KindScope<'_>,
) -> Result<Kind, KindDenotationError> {
    let mut denoted = Vec::with_capacity(fields.len());
    for field in fields {
        denoted.push((
            field.label.clone(),
            denote_normalized_kind(&field.ty, scope)?,
        ));
    }
    denoted.sort_by(|left, right| left.0.cmp(&right.0));
    let mut kind = match tail {
        Some(tail) => denote_normalized_kind(tail, scope)?,
        None => Kind::RowEmpty,
    };
    for (label, field) in denoted.into_iter().rev() {
        kind = Kind::RowExtend {
            label,
            field: Box::new(field),
            tail: Box::new(kind),
        };
    }
    Ok(kind)
}
