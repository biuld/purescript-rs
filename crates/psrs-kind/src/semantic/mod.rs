//! Kind checking for resolved, alias-free semantic terms with explicit arguments.

use crate::{
    CheckedKindEnv, InstantiatedKindArguments, Kind, KindError, KindState, KindedType,
    KindedUnificationError,
};
use psrs_hir::{BuiltinType, TypeId};
use psrs_span::TextRange;
use std::collections::{HashMap, HashSet};

mod constructors;
pub(crate) mod elaborate;
mod infer;

/// Context failures retain the original equation cause, without presenting a
/// malformed checked environment as an ordinary source kind mismatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticKindError {
    Kind(KindError),
    InvalidContext(KindError),
}

impl SemanticKindError {
    pub fn official_error_code(self) -> Option<&'static str> {
        match self {
            Self::Kind(error) => error.official_error_code(),
            Self::InvalidContext(_) => None,
        }
    }

    pub fn cause(self) -> KindError {
        match self {
            Self::Kind(error) | Self::InvalidContext(error) => error,
        }
    }

    fn context(self) -> Self {
        Self::InvalidContext(self.cause())
    }
}

impl From<KindError> for SemanticKindError {
    fn from(error: KindError) -> Self {
        Self::Kind(error)
    }
}

fn malformed(span: TextRange, message: &'static str) -> SemanticKindError {
    SemanticKindError::Kind(KindError {
        code: "InvalidHir",
        span,
        message,
    })
}

enum Context<'a> {
    Checked(&'a CheckedKindEnv),
    Source {
        schemes: &'a HashMap<TypeId, crate::KindScheme>,
        local: &'a HashMap<TypeId, psrs_hir::ModuleId>,
    },
}

struct Checker<'a> {
    state: &'a mut KindState,
    context: Context<'a>,
    constructors: HashMap<TypeId, Kind>,
    checking_constructors: HashSet<TypeId>,
    checking_variables: HashSet<u32>,
}

impl KindState {
    /// Checks both supplied terms and the resulting explicit application.
    pub fn apply_checked_kind_argument(
        &mut self,
        function: &KindedType,
        argument: &KindedType,
        environment: &CheckedKindEnv,
        span: TextRange,
    ) -> Result<KindedType, SemanticKindError> {
        let saved = self.clone();
        let result = (|| {
            let mut checker = Checker::new(self, environment);
            checker.validate(function, span)?;
            checker.validate(argument, span)?;
            let applied = checker
                .state
                .apply_kind_argument(function, argument, span)?;
            checker.validate(&applied, span)?;
            Ok(applied)
        })();
        if result.is_err() {
            *self = saved;
        }
        result
    }

    /// Retains and checks all synthesized arguments, including unused ones.
    /// Generalization and final closure remain producer obligations.
    pub fn instantiate_checked_kind_arguments(
        &mut self,
        function: KindedType,
        environment: &CheckedKindEnv,
        span: TextRange,
    ) -> Result<InstantiatedKindArguments, SemanticKindError> {
        let saved = self.clone();
        let result = (|| {
            let mut checker = Checker::new(self, environment);
            checker.validate(&function, span)?;
            let instance = checker.state.instantiate_kind_arguments(function, span)?;
            checker.validate(&instance.ty, span)?;
            for argument in &instance.arguments {
                checker.validate(argument, span)?;
            }
            Ok(instance)
        })();
        if result.is_err() {
            *self = saved;
        }
        result
    }

    /// Validates both components, their reachable metadata, and all live
    /// bindings. Unrelated unbound cells are outside this check's scope.
    /// This is a check at the current graph state, not a permanent
    /// certificate that permits subsequent unchecked mutation.
    pub fn validate_kinded(
        &mut self,
        term: &KindedType,
        environment: &CheckedKindEnv,
        span: TextRange,
    ) -> Result<(), SemanticKindError> {
        let saved = self.clone();
        let result = Checker::new(self, environment).validate(term, span);
        if result.is_err() {
            *self = saved;
        }
        result
    }

    /// Checks inputs and every live resulting binding around the two equations.
    /// All inference, imported identities, equations and metadata roll back
    /// together on failure. Ordinary template helpers remain separate.
    pub fn unify_checked_kinded(
        &mut self,
        left: &KindedType,
        right: &KindedType,
        environment: &CheckedKindEnv,
        span: TextRange,
    ) -> Result<(), KindedUnificationError> {
        let saved = self.clone();
        let result = (|| {
            let mut checker = Checker::new(self, environment);
            checker
                .validate(left, span)
                .map_err(KindedUnificationError::Input)?;
            checker
                .validate(right, span)
                .map_err(KindedUnificationError::Input)?;
            checker
                .state
                .unify(left.kind.clone(), right.kind.clone(), span)
                .map_err(KindedUnificationError::Kind)?;
            checker
                .state
                .unify(left.ty.clone(), right.ty.clone(), span)
                .map_err(KindedUnificationError::Value)?;
            checker
                .validate_bindings(span)
                .map_err(KindedUnificationError::Binding)
        })();
        if result.is_err() {
            *self = saved;
        }
        result
    }
}

impl<'a> Checker<'a> {
    fn new(state: &'a mut KindState, environment: &'a CheckedKindEnv) -> Self {
        Self {
            state,
            context: Context::Checked(environment),
            constructors: HashMap::new(),
            checking_constructors: HashSet::new(),
            checking_variables: HashSet::new(),
        }
    }

    fn validate(&mut self, term: &KindedType, span: TextRange) -> Result<(), SemanticKindError> {
        self.expect_type(&term.kind, span)?;
        let inferred = self.infer(&term.ty, span)?;
        self.state.unify(inferred, term.kind.clone(), span)?;
        self.validate_bindings(span)
    }

    fn validate_bindings(&mut self, span: TextRange) -> Result<(), SemanticKindError> {
        // Checking can solve other kind cells. Revisit until all newly produced
        // bindings have been checked; old typed bindings are checked as well.
        let mut checked = HashSet::new();
        loop {
            let pending = self
                .state
                .live_binding_kinds()
                .into_iter()
                .filter(|(id, _)| !checked.contains(id))
                .collect::<Vec<_>>();
            if pending.is_empty() {
                return Ok(());
            }
            for (id, kind) in pending {
                if kind.is_none() {
                    return Err(malformed(span, "semantic binding has no recorded kind").context());
                }
                self.infer_variable(id, span)?;
                checked.insert(id);
            }
        }
    }

    fn check_type_term(&mut self, term: &Kind, span: TextRange) -> Result<Kind, SemanticKindError> {
        let pair = self.elaborate(term, span)?;
        let pair = self.source_instance(pair, span)?;
        self.state.unify(pair.kind, crate::type_kind(), span)?;
        Ok(self.state.resolve(pair.ty))
    }

    fn expect_type(&mut self, term: &Kind, span: TextRange) -> Result<(), SemanticKindError> {
        self.check_type_term(term, span)?;
        Ok(())
    }
}
