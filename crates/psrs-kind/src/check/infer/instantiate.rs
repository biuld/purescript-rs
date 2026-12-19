//! Scheme uses retain kinds and distinguish live producer cells from imports.

use super::*;

impl Checker<'_> {
    pub(super) fn instantiate_imported_scheme(
        &mut self,
        scheme: &KindScheme,
        span: TextRange,
    ) -> Kind {
        match self.state.instantiate_scheme(scheme) {
            Ok(instance) => {
                if self.in_closed_type {
                    for (source, fresh) in scheme.variables.iter().zip(&instance.variables) {
                        if crate::occurs(*source, &scheme.kind) {
                            self.closed_unknowns.push(*fresh);
                        }
                    }
                }
                instance.kind
            }
            Err(_) => {
                self.report(
                    "InvalidHir",
                    span,
                    "imported kind scheme has incomplete quantification metadata",
                );
                self.fresh()
            }
        }
    }

    pub(super) fn instantiate_declared_scheme(
        &mut self,
        scheme: &KindScheme,
        span: TextRange,
    ) -> Kind {
        let mut variables = scheme.variables.clone();
        for binder in &scheme.binders {
            if !variables.contains(&binder.variable) {
                variables.push(binder.variable);
            }
        }
        let mut sorts = Vec::new();
        for variable in &variables {
            let sort = scheme
                .binders
                .iter()
                .find(|binder| binder.variable == *variable)
                .map(|binder| self.state.resolve(binder.kind.clone()))
                .or_else(|| self.state.variable_kind(*variable));
            let Some(sort) = sort else {
                self.report("InvalidHir", span, "kind parameter has no recorded kind");
                return self.fresh();
            };
            sorts.push(sort);
        }
        // Only quantified cells are copied. Other live cells can still be
        // constrained by this declaration's definition and remain shared.
        let kind = self.state.resolve(scheme.kind.clone());
        let mapping = variables
            .iter()
            .map(|id| (*id, self.state.fresh()))
            .collect::<HashMap<_, _>>();
        self.state.install_variable_kinds(
            variables
                .iter()
                .zip(sorts)
                .map(|(id, sort)| {
                    let Kind::Variable(fresh) = mapping[id] else {
                        unreachable!()
                    };
                    (fresh, substitute(&sort, &mapping))
                })
                .collect(),
        );
        if self.in_closed_type {
            for variable in variables {
                if crate::occurs(variable, &kind) {
                    let Kind::Variable(fresh) = mapping[&variable] else {
                        unreachable!()
                    };
                    self.closed_unknowns.push(fresh);
                }
            }
        }
        substitute(&kind, &mapping)
    }
}
