//! Kind unknowns left inside a constructor field or a synonym body.
//!
//! Official `checkTypeQuantification` rejects a `forall`, a kind application,
//! or a constrained type that still contains an unknown there. Those positions
//! do not implicitly generalize it.

use super::*;

impl Checker<'_> {
    /// A fresh kind variable. Inside a closed type it is recorded so
    /// [`Self::report_closed_unknowns`] can see that it was never solved.
    pub(super) fn fresh_closed_unknown(&mut self) -> Kind {
        let kind = self.fresh();
        if self.in_closed_type
            && let Kind::Variable(variable) = kind
        {
            self.closed_unknowns.push(variable);
        }
        kind
    }

    /// Instantiates an inferred scheme's flexible parameter kinds, leaving the
    /// declaration being checked on its shared variables.
    pub(super) fn instantiate_inferred(&mut self, scheme: &KindScheme) -> Kind {
        // Freshen equivalence classes after resolving their shared equations.
        // Substituting into the unresolved spine would leave aliases of one
        // variable attached to the declaration while replacing its other uses.
        let kind = self.state.resolve(scheme.kind.clone());
        let mut free = Vec::new();
        collect_kind_variables(&kind, &mut free);
        free.sort_unstable();
        free.dedup();
        let mut mapping = self
            .state
            .rigid_variables()
            .chain(self.guarded_kinds.iter().copied())
            .map(|id| (id, Kind::Variable(id)))
            .collect::<HashMap<_, _>>();
        let instantiated = self.state.freshen_kind_variables(kind, &mut mapping);
        if self.in_closed_type {
            for variable in free {
                if let Some(Kind::Variable(fresh)) = mapping.get(&variable)
                    && *fresh != variable
                {
                    self.closed_unknowns.push(*fresh);
                }
            }
        }
        instantiated
    }

    /// Kind-checks `ty` as a constructor field or synonym body.
    pub(super) fn kind_of_closed_type(&mut self, ty: &hir::Type, scope: &mut TypeScope) -> Kind {
        self.in_closed_type = true;
        self.closed_unknowns.clear();
        let kind = self.kind_of_type(ty, scope);
        self.in_closed_type = false;
        kind
    }

    /// Reports `QuantificationCheckFailureInType` when a closed type still
    /// holds a kind unknown. A variable solved to a concrete kind, to this
    /// declaration's own parameter, or to a variable that appears in the
    /// declaration's kind is one generalization may keep. `forall a. f a -> g a`
    /// is the last of those: `a`'s kind is the parameter kind the synonym
    /// quantifies, not an unknown left inside the field.
    pub(super) fn report_closed_unknowns(&mut self, span: TextRange) {
        let mut generalized = Vec::new();
        if let Some(kind) = self
            .current_type
            .and_then(|id| self.schemes.get(&id).map(|scheme| scheme.kind.clone()))
        {
            collect_kind_variables(&self.state.resolve(kind), &mut generalized);
        }
        let unknowns = std::mem::take(&mut self.closed_unknowns);
        for variable in unknowns {
            let Kind::Variable(resolved) = self.state.resolve(Kind::Variable(variable)) else {
                continue;
            };
            if self.state.is_rigid(resolved)
                || self.kind_is_guarded(resolved)
                || generalized.contains(&resolved)
            {
                continue;
            }
            self.report(
                QUANTIFICATION_CHECK_FAILURE_IN_TYPE,
                span,
                "cannot unambiguously generalize kinds appearing in the elaborated type",
            );
            return;
        }
    }

    /// Reports `VisibleQuantificationCheckFailureInType` when a synonym's
    /// generalized kind still names a type variable.
    ///
    /// Official `checkVisibleTypeQuantification` collects `freeTypeVariables`
    /// of the generalized synonym kind. `(TProxy :: KProxy k)` makes that kind
    /// mention `k`. A kind unknown is a different error.
    pub(super) fn report_visible_type_quantification(
        &mut self,
        span: TextRange,
        scope: &TypeScope,
    ) {
        let Some(id) = self.current_type else {
            return;
        };
        let Some(scheme) = self.schemes.get(&id) else {
            return;
        };
        let kind = self.state.resolve(scheme.kind.clone());
        let mut source_name = None;
        let mut free_source_variable = false;
        crate::visit_free_variables(&kind, |id| {
            if !scheme.variables.contains(&id) && self.state.is_rigid(id) {
                free_source_variable = true;
                source_name = scope
                    .iter()
                    .find_map(|(name, binding)| {
                        (binding.ty == Kind::Variable(id)).then_some(name.as_str())
                    })
                    .or(source_name);
            }
        });
        let message = match first_type_variable(&kind).or(source_name) {
            Some(name) => format!("Visible dependent quantification of type variable {name} is not supported."),
            None if free_source_variable => "Visible dependent quantification of a locally bound type variable is not supported.".into(),
            None => return,
        };
        self.report(VISIBLE_QUANTIFICATION_CHECK_FAILURE_IN_TYPE, span, message);
    }

    fn kind_is_guarded(&self, variable: u32) -> bool {
        self.guarded_kinds.iter().any(|guarded| {
            *guarded == variable
                || matches!(
                    self.state.resolve(Kind::Variable(*guarded)),
                    Kind::Variable(resolved) if resolved == variable
                )
        })
    }
}

/// The first type variable left in `kind`, if the generalized kind still
/// mentions one.
fn first_type_variable(kind: &Kind) -> Option<&str> {
    match kind {
        Kind::TypeVariable(name) => Some(name),
        Kind::App(function, argument)
        | Kind::Function(function, argument)
        | Kind::KindApplication(function, argument) => {
            first_type_variable(function).or_else(|| first_type_variable(argument))
        }
        Kind::RowExtend { field, tail, .. } => {
            first_type_variable(field).or_else(|| first_type_variable(tail))
        }
        Kind::ForAll { kind, body, .. } => {
            first_type_variable(kind).or_else(|| first_type_variable(body))
        }
        Kind::Constrained { constraints, body } => constraints
            .iter()
            .flat_map(|constraint| constraint.all_arguments())
            .find_map(first_type_variable)
            .or_else(|| first_type_variable(body)),
        Kind::Variable(_)
        | Kind::Builtin(_)
        | Kind::Named(_)
        | Kind::IntegerLiteral(_)
        | Kind::SymbolLiteral(_)
        | Kind::RowEmpty => None,
    }
}
