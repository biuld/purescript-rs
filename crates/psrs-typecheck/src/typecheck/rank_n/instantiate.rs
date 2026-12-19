use super::super::unify::substitute;
use super::super::*;

impl Checker {
    pub(in crate::typecheck) fn freshen_foralls(&mut self, ty: &InferType) -> InferType {
        self.freshen_foralls_with_kinds(ty, &HashMap::new())
    }

    /// Alpha-renames structural binders, transporting the kind renaming owned
    /// by the enclosing scheme use. Unmapped free kinds remain in context.
    pub(in crate::typecheck) fn freshen_foralls_with_kinds(
        &mut self,
        ty: &InferType,
        kind_mapping: &HashMap<u32, Kind>,
    ) -> InferType {
        match ty {
            InferType::ForAll {
                variables,
                visible,
                body,
            } => {
                let mapping = self.rename_type_variables(variables.iter().copied(), kind_mapping);
                let mut fresh_variables = Vec::with_capacity(variables.len());
                let mut fresh_visible = Vec::with_capacity(variables.len());
                for (index, variable) in variables.iter().enumerate() {
                    if let Some(InferType::Variable(fresh)) = mapping.get(variable) {
                        self.state.rigid.insert(*fresh);
                        if let Some(name) = self.scope.type_variable_names.get(variable).cloned() {
                            self.scope.type_variable_names.insert(*fresh, name);
                        }
                        fresh_variables.push(*fresh);
                        fresh_visible.push(visible.get(index).copied().unwrap_or(false));
                    }
                }
                let body = substitute(body, &mapping);
                InferType::ForAll {
                    variables: fresh_variables,
                    visible: fresh_visible,
                    body: Box::new(self.freshen_foralls_with_kinds(&body, kind_mapping)),
                }
            }
            InferType::Constrained { constraints, body } => InferType::Constrained {
                constraints: constraints
                    .iter()
                    .map(|constraint| ClassConstraint {
                        arguments: constraint
                            .arguments
                            .iter()
                            .map(|ty| self.freshen_foralls_with_kinds(ty, kind_mapping))
                            .collect(),
                        ..constraint.clone()
                    })
                    .collect(),
                body: Box::new(self.freshen_foralls_with_kinds(body, kind_mapping)),
            },
            InferType::Application(function, argument) => InferType::Application(
                Box::new(self.freshen_foralls_with_kinds(function, kind_mapping)),
                Box::new(self.freshen_foralls_with_kinds(argument, kind_mapping)),
            ),
            InferType::RowExtend { label, ty, tail } => InferType::RowExtend {
                label: label.clone(),
                ty: Box::new(self.freshen_foralls_with_kinds(ty, kind_mapping)),
                tail: Box::new(self.freshen_foralls_with_kinds(tail, kind_mapping)),
            },
            other => other.clone(),
        }
    }

    pub(in crate::typecheck) fn instantiate_type_variables(
        &mut self,
        variables: impl IntoIterator<Item = u32>,
        kinds: &HashMap<u32, Kind>,
    ) -> HashMap<u32, InferType> {
        self.instantiate_type_variables_with_kinds(variables, kinds, &mut HashMap::new())
    }

    /// One kind map spans the entire scheme use, including visible binders and
    /// kinds of structural forall variables in its body and constraints.
    pub(in crate::typecheck) fn instantiate_type_variables_with_kinds(
        &mut self,
        variables: impl IntoIterator<Item = u32>,
        kinds: &HashMap<u32, Kind>,
        kind_mapping: &mut HashMap<u32, Kind>,
    ) -> HashMap<u32, InferType> {
        self.copy_type_variables(variables, kinds, |checker, kind| {
            checker.instantiate_kind(kind, kind_mapping)
        })
    }

    /// Opening a structural type quantifier substitutes type values; it does
    /// not generalize or instantiate the free kinds of its enclosing context.
    pub(in crate::typecheck) fn open_type_variables(
        &mut self,
        variables: impl IntoIterator<Item = u32>,
    ) -> HashMap<u32, InferType> {
        self.rename_type_variables(variables, &HashMap::new())
    }

    fn rename_type_variables(
        &mut self,
        variables: impl IntoIterator<Item = u32>,
        mapping: &HashMap<u32, Kind>,
    ) -> HashMap<u32, InferType> {
        self.copy_type_variables(variables, &HashMap::new(), |checker, kind| {
            psrs_kind::substitute(&checker.state.kinds.resolve(kind), mapping)
        })
    }

    fn copy_type_variables(
        &mut self,
        variables: impl IntoIterator<Item = u32>,
        kinds: &HashMap<u32, Kind>,
        mut copy_kind: impl FnMut(&mut Self, Kind) -> Kind,
    ) -> HashMap<u32, InferType> {
        let mut mapping = HashMap::new();
        for variable in variables {
            let kind = kinds
                .get(&variable)
                .cloned()
                .or_else(|| self.recorded_kind(variable));
            let InferType::Variable(fresh) = self.fresh() else {
                unreachable!()
            };
            if let Some(kind) = kind {
                let kind = copy_kind(self, kind);
                self.record_variable_kind(fresh, kind);
            }
            mapping.insert(variable, InferType::Variable(fresh));
        }
        mapping
    }

    /// Replaces the kind variables of one instantiation with fresh ones. The
    /// mapping is shared across every binder of the same instantiation, so a
    /// kind variable occurring in two of them stays one variable, and the
    /// replacement itself is `psrs-kind`'s substitution rather than a walk of
    /// the kind language here.
    ///
    /// The recorded kind is resolved first. A signature application such as
    /// `TProxy a` binds `a`'s kind variable to `Type`; freshening that variable
    /// before reading the substitution would drop the binding.
    pub(in crate::typecheck) fn instantiate_kind(
        &mut self,
        kind: Kind,
        mapping: &mut HashMap<u32, Kind>,
    ) -> Kind {
        self.state.kinds.freshen_kind_variables(kind, mapping)
    }
}
