//! The one kind solver: one substitution over kind variables, one occurs check,
//! and the two equation operations every kind check in the compiler goes
//! through. A kind that is accepted in one position cannot be rejected in
//! another, because there is only one solver.

use crate::check::{INFINITE_KIND, KINDS_DO_NOT_UNIFY};
use crate::kind::Kind;
use psrs_span::TextRange;
use std::collections::{HashMap, HashSet};

mod binding;
mod scopes;
mod substitute;
mod unify;

pub use scopes::KindScopeCheckpoint;
pub use substitute::{occurs, substitute};
pub use unify::{bind_kind_variable, unify_kind};

/// A kind equation with no solution, carrying the official PureScript
/// `errorCode` reported for it and the span of the offending application.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KindError {
    pub code: &'static str,
    pub span: TextRange,
    pub message: &'static str,
}

impl KindError {
    /// Only semantic equation failures have source-language error codes.
    pub fn official_error_code(self) -> Option<&'static str> {
        match self.code {
            KINDS_DO_NOT_UNIFY | INFINITE_KIND => Some(self.code),
            _ => None,
        }
    }
}

fn kinds_do_not_unify(span: TextRange) -> KindError {
    KindError {
        code: KINDS_DO_NOT_UNIFY,
        span,
        message: "kinds do not unify",
    }
}

fn infinite_kind(span: TextRange) -> KindError {
    KindError {
        code: INFINITE_KIND,
        span,
        message: "the kind of this declaration is infinite",
    }
}

/// The mutable state kind inference maintains: the substitution over kind
/// variables, the next variable to allocate, and the rigid variables that came
/// from `forall` binders. Every kind equation solves through one of these, so a
/// type and its recorded kind cannot disagree after a binding.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KindState {
    substitution: HashMap<u32, Kind>,
    next_variable: u32,
    rigid: HashSet<u32>,
    variable_kinds: HashMap<u32, Kind>,
    levels: HashMap<u32, u32>,
    scope_depth: u32,
    variable_scopes: HashMap<u32, u64>,
    scope_path: Vec<u64>,
    next_scope: u64,
}

impl KindState {
    /// A state whose first allocated variable is `next`. This keeps a variable
    /// reserved for a compiler-owned scheme that other allocations must not
    /// reuse.
    pub fn starting_at(next: u32) -> Self {
        Self {
            next_variable: next,
            levels: (0..next).map(|id| (id, 0)).collect(),
            variable_scopes: (0..next).map(|id| (id, 0)).collect(),
            ..Self::default()
        }
    }

    /// Allocates a fresh kind variable.
    pub fn fresh(&mut self) -> Kind {
        let variable = self.next_variable;
        self.next_variable += 1;
        self.levels.insert(variable, self.scope_depth);
        self.variable_scopes
            .insert(variable, self.scope_path.last().copied().unwrap_or(0));
        Kind::Variable(variable)
    }

    /// Allocates a variable with the producer-supplied kind. This records a
    /// fact; it does not infer or validate the supplied kind's source syntax.
    pub fn fresh_with_kind(&mut self, kind: Kind) -> Kind {
        let Kind::Variable(variable) = self.fresh() else {
            unreachable!()
        };
        self.variable_kinds.insert(variable, kind);
        Kind::Variable(variable)
    }

    /// Reads a solver cell's recorded kind. Lexical forall binders are read
    /// through their own scopes, not through unrelated equal numeric cell ids.
    /// An untyped algebraic variable stays explicitly missing metadata.
    pub fn variable_kind(&self, variable: u32) -> Option<Kind> {
        self.variable_kinds
            .get(&variable)
            .map(|kind| self.resolve(kind.clone()))
    }

    pub(crate) fn install_variable_kinds(&mut self, kinds: Vec<(u32, Kind)>) {
        for (variable, kind) in kinds {
            assert!(
                !self.variable_kinds.contains_key(&variable),
                "fresh cell already has a kind"
            );
            self.variable_kinds.insert(variable, kind);
        }
    }

    /// The next variable id this state will allocate.
    #[cfg(test)]
    pub(crate) fn peek_next(&self) -> u32 {
        self.next_variable
    }

    /// Retains scratch allocations without keeping speculative equations on
    /// existing cells. Sorts, rigidity and scope levels of new cells travel
    /// together, and their identities cannot be recycled by the live state.
    pub(crate) fn reserve_allocations(&mut self, scratch: &Self) {
        debug_assert_eq!(self.scope_path, scratch.scope_path);
        for id in self.next_variable..scratch.next_variable {
            self.levels.insert(id, scratch.levels[&id]);
            self.variable_scopes
                .insert(id, scratch.variable_scopes[&id]);
            if scratch.is_rigid(id) {
                self.rigid.insert(id);
            }
            if let Some(kind) = scratch.variable_kind(id) {
                self.variable_kinds.insert(id, kind);
            }
        }
        self.next_variable = scratch.next_variable;
        self.next_scope = self.next_scope.max(scratch.next_scope);
    }

    /// Marks `variable` rigid, so no use can bind it. A `forall` binder is rigid
    /// for as long as the binder is in scope, which is what makes a skolem escape
    /// an error rather than a silent binding.
    pub fn make_rigid(&mut self, variable: u32) {
        self.rigid.insert(variable);
    }

    /// Whether `variable` is a rigid `forall` binder.
    pub fn is_rigid(&self, variable: u32) -> bool {
        self.rigid.contains(&variable)
    }

    pub(crate) fn rigid_variables(&self) -> impl Iterator<Item = u32> + '_ {
        self.rigid.iter().copied()
    }

    /// Resolves a variable chain without descending beneath binders. Scoped
    /// conversions supply the lexical identities that must remain untouched.
    pub(crate) fn resolve_head_with(&self, mut kind: Kind, bound: impl Fn(u32) -> bool) -> Kind {
        while let Kind::Variable(variable) = kind {
            if bound(variable) {
                return Kind::Variable(variable);
            }
            match self.substitution.get(&variable) {
                Some(value) => kind = value.clone(),
                None => return Kind::Variable(variable),
            }
        }
        kind
    }

    /// Reads solver solutions while respecting lexical forall scopes.
    pub fn resolve(&self, kind: Kind) -> Kind {
        self.resolve_scoped(kind, &mut HashSet::new())
    }

    fn resolve_scoped(&self, kind: Kind, bound: &mut HashSet<u32>) -> Kind {
        match self.resolve_head_with(kind, |id| bound.contains(&id)) {
            Kind::App(function, argument) => Kind::app(
                self.resolve_scoped(*function, bound),
                self.resolve_scoped(*argument, bound),
            ),
            Kind::KindApplication(function, argument) => Kind::KindApplication(
                Box::new(self.resolve_scoped(*function, bound)),
                Box::new(self.resolve_scoped(*argument, bound)),
            ),
            Kind::Constrained { constraints, body } => Kind::Constrained {
                constraints: constraints
                    .into_iter()
                    .map(|constraint| {
                        constraint.map_arguments(|argument| self.resolve_scoped(argument, bound))
                    })
                    .collect(),
                body: Box::new(self.resolve_scoped(*body, bound)),
            },
            Kind::Function(parameter, result) => Kind::Function(
                Box::new(self.resolve_scoped(*parameter, bound)),
                Box::new(self.resolve_scoped(*result, bound)),
            ),
            Kind::RowExtend { label, field, tail } => Kind::RowExtend {
                label,
                field: Box::new(self.resolve_scoped(*field, bound)),
                tail: Box::new(self.resolve_scoped(*tail, bound)),
            },
            Kind::ForAll {
                variable,
                visible,
                kind,
                body,
            } => {
                let kind = self.resolve_scoped(*kind, bound);
                let introduced = bound.insert(variable);
                let body = self.resolve_scoped(*body, bound);
                if introduced {
                    bound.remove(&variable);
                }
                Kind::ForAll {
                    variable,
                    visible,
                    kind: Box::new(kind),
                    body: Box::new(body),
                }
            }
            atomic => atomic,
        }
    }

    /// Solves `left = right` through this state. See [`unify_kind`].
    pub fn unify(&mut self, left: Kind, right: Kind, span: TextRange) -> Result<(), KindError> {
        unify_kind(self, left, right, span)
    }
}
