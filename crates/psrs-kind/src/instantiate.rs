//! Instantiation across solver namespaces, through the common lexical closure.

use crate::{Kind, KindBinder, KindScheme, KindState};
use std::collections::{HashMap, HashSet};

/// A checked scheme's complete fresh instance. Variables and binder metadata
/// retain the producer's order; identities belong to the consumer's solver.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstantiatedKindScheme {
    pub kind: Kind,
    pub variables: Vec<u32>,
    pub binders: Vec<KindBinder>,
}

/// A scheme cannot be instantiated without its quantification metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnquantifiedKindVariable(pub u32);

/// Visits free solver-variable occurrences in lexical traversal order.
/// A binder's sort precedes its scope, and repeated occurrences stay repeated.
pub fn visit_free_variables(kind: &Kind, mut visit: impl FnMut(u32)) {
    fn walk(kind: &Kind, bound: &mut Vec<u32>, visit: &mut impl FnMut(u32)) {
        match kind {
            Kind::Variable(id) if !bound.contains(id) => visit(*id),
            Kind::Variable(_) => {}
            Kind::App(head, argument)
            | Kind::Function(head, argument)
            | Kind::KindApplication(head, argument) => {
                walk(head, bound, visit);
                walk(argument, bound, visit);
            }
            Kind::ForAll {
                variable,
                kind,
                body,
                ..
            } => {
                walk(kind, bound, visit);
                bound.push(*variable);
                walk(body, bound, visit);
                bound.pop();
            }
            Kind::Constrained { constraints, body } => {
                for argument in constraints
                    .iter()
                    .flat_map(|constraint| constraint.all_arguments())
                {
                    walk(argument, bound, visit);
                }
                walk(body, bound, visit);
            }
            Kind::RowExtend { field, tail, .. } => {
                walk(field, bound, visit);
                walk(tail, bound, visit);
            }
            Kind::Builtin(_)
            | Kind::Named(_)
            | Kind::TypeVariable(_)
            | Kind::IntegerLiteral(_)
            | Kind::SymbolLiteral(_)
            | Kind::RowEmpty => {}
        }
    }
    walk(kind, &mut Vec::new(), &mut visit);
}

impl KindState {
    /// Imports a zonked checked scheme without interpreting producer ids as
    /// consumer solver cells. Nested lexical binders and free parameters are
    /// renamed jointly, including parameters used only in binder sorts.
    /// Invalid metadata is rejected before the consumer allocates anything.
    pub fn instantiate_scheme(
        &mut self,
        scheme: &KindScheme,
    ) -> Result<InstantiatedKindScheme, UnquantifiedKindVariable> {
        let mut ids = scheme.variables.clone();
        for binder in &scheme.binders {
            if !ids.contains(&binder.variable) {
                ids.push(binder.variable);
            }
        }
        let allowed = ids.iter().copied().collect::<HashSet<_>>();
        let mut payload = ids.iter().copied().map(Kind::Variable).collect::<Vec<_>>();
        payload.extend(scheme.binders.iter().map(|binder| binder.kind.clone()));
        payload.push(scheme.kind.clone());
        for kind in &payload {
            let mut missing = None;
            visit_free_variables(kind, |id| {
                if !allowed.contains(&id) && missing.is_none() {
                    missing = Some(id);
                }
            });
            if let Some(id) = missing {
                return Err(UnquantifiedKindVariable(id));
            }
        }
        // Published schemes have already been zonked by their producer. An
        // empty resolver closes their lexical template, never the consumer's
        // unrelated substitutions under the same numeric ids.
        let closed = KindState::default().close_kinds(&payload);
        let instance = self.instantiate_closed_kinds(&closed);
        let mapping = ids
            .iter()
            .zip(&instance)
            .map(|(old, fresh)| {
                let Kind::Variable(id) = fresh else {
                    unreachable!("closed parameters reopen as variables")
                };
                (*old, *id)
            })
            .collect::<HashMap<_, _>>();
        let result = InstantiatedKindScheme {
            kind: instance.last().expect("scheme body retained").clone(),
            variables: scheme.variables.iter().map(|id| mapping[id]).collect(),
            binders: scheme
                .binders
                .iter()
                .enumerate()
                .map(|(index, binder)| KindBinder {
                    variable: mapping[&binder.variable],
                    kind: instance[ids.len() + index].clone(),
                })
                .collect(),
        };
        self.install_variable_kinds(
            result
                .binders
                .iter()
                .map(|binder| (binder.variable, binder.kind.clone()))
                .collect(),
        );
        Ok(result)
    }

    /// Freshens solver-owned variables and their recorded kinds jointly.
    /// The map is shared across one instantiation. Insert before visiting a
    /// sort so dependency sharing is retained; absent metadata stays absent.
    /// Imported lexical binders first enter this namespace through the closure.
    pub fn freshen_kind_variables(&mut self, kind: Kind, mapping: &mut HashMap<u32, Kind>) -> Kind {
        let kind = self.resolve(kind);
        let mut variables = Vec::new();
        visit_free_variables(&kind, |id| {
            if !variables.contains(&id) {
                variables.push(id);
            }
        });
        for variable in variables {
            if mapping.contains_key(&variable) {
                continue;
            }
            let fresh = self.fresh();
            mapping.insert(variable, fresh.clone());
            if let Some(sort) = self.variable_kind(variable) {
                let sort = self.freshen_kind_variables(sort, mapping);
                let Kind::Variable(id) = fresh else {
                    unreachable!()
                };
                self.install_variable_kinds(vec![(id, sort)]);
            }
        }
        crate::substitute(&kind, mapping)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::type_kind;
    use psrs_hir::BuiltinType;
    use psrs_span::TextRange;

    #[test]
    fn free_occurrences_keep_sort_scope_and_traversal_order() {
        let kind = Kind::ForAll {
            variable: 5,
            visible: false,
            kind: Box::new(Kind::Variable(5)),
            body: Box::new(Kind::Function(
                Box::new(Kind::Variable(5)),
                Box::new(Kind::app(Kind::Variable(6), Kind::Variable(6))),
            )),
        };
        let mut found = Vec::new();
        visit_free_variables(&kind, |id| found.push(id));
        assert_eq!(found, [5, 6, 6]);
    }

    #[test]
    fn missing_quantification_is_rejected_before_allocation() {
        let mut state = KindState::default();
        let next = state.peek_next();
        assert_eq!(
            state.instantiate_scheme(&KindScheme::monomorphic(Kind::Variable(7))),
            Err(UnquantifiedKindVariable(7)),
        );
        assert_eq!(state.peek_next(), next);
    }

    #[test]
    fn producer_ids_do_not_read_consumer_solutions_or_capture_parameters() {
        let scheme = KindScheme {
            variables: vec![1],
            binders: vec![],
            kind: Kind::ForAll {
                variable: 0,
                visible: false,
                kind: Box::new(type_kind()),
                body: Box::new(Kind::Function(
                    Box::new(Kind::Variable(1)),
                    Box::new(Kind::Variable(0)),
                )),
            },
        };
        let mut state = KindState::default();
        let old = state.fresh();
        state
            .unify(old, Kind::RowEmpty, TextRange::new(0, 1))
            .unwrap();
        let instance = state.instantiate_scheme(&scheme).unwrap();
        let Kind::ForAll { variable, body, .. } = instance.kind else {
            unreachable!()
        };
        let Kind::Function(parameter, bound) = *body else {
            unreachable!()
        };
        assert_eq!(*parameter, Kind::Variable(instance.variables[0]));
        assert_eq!(*bound, Kind::Variable(variable));
        assert_ne!(variable, instance.variables[0]);
        assert!(state.is_rigid(variable));
        assert!(!state.is_rigid(instance.variables[0]));
    }

    #[test]
    fn binder_only_parameters_and_dependent_sorts_share_one_instance() {
        let scheme = KindScheme {
            variables: vec![2],
            binders: vec![
                KindBinder {
                    variable: 1,
                    kind: type_kind(),
                },
                KindBinder {
                    variable: 2,
                    kind: Kind::Variable(1),
                },
            ],
            kind: Kind::Function(Box::new(Kind::Variable(2)), Box::new(type_kind())),
        };
        let mut state = KindState::default();
        let first = state.instantiate_scheme(&scheme).unwrap();
        let second = state.instantiate_scheme(&scheme).unwrap();
        assert_eq!(first.variables, [first.binders[1].variable]);
        assert_eq!(
            first.binders[1].kind,
            Kind::Variable(first.binders[0].variable)
        );
        state
            .unify(
                first.binders[1].kind.clone(),
                Kind::Builtin(BuiltinType::Symbol),
                TextRange::new(0, 1),
            )
            .unwrap();
        assert_eq!(
            state.resolve(first.binders[1].kind.clone()),
            Kind::Builtin(BuiltinType::Symbol)
        );
        assert_eq!(
            state.resolve(second.binders[1].kind.clone()),
            second.binders[1].kind
        );
        assert_ne!(first.variables, second.variables);
    }
}
