//! The search over givens, superclass paths, and instances, and the primitive
//! rule's entry into it.

use super::super::super::prim::requeue::RequeueChain;
use super::super::super::prim::{PrimitiveDispatch, is_report_only};
use super::super::super::unify::substitute;
use super::super::fundeps::collect_infer_variables;
use super::entry::{SolveDepth, UnsolvedPolicy};
use crate::typecheck::*;
impl Checker {
    /// Solves one wanted constraint, consulting givens, the primitive rule
    /// table, and instance search in that order.
    ///
    /// The registered rule's evidence classification owns its position. Proof
    /// boundaries and runtime relation dictionaries precede givens; report rules
    /// may propagate through a lexical dictionary first. A declined rule leaves
    /// the ordinary given, superclass, and instance paths available.
    ///
    /// An instance's context is solved recursively before the instance is
    /// selected.
    pub(in crate::typecheck) fn solve_constraint(
        &mut self,
        constraint: &WantedConstraint,
        depth: SolveDepth,
        policy: UnsolvedPolicy,
    ) -> Option<WantedSolution> {
        let mut chain = RequeueChain::seeded(self, constraint);
        self.solve_constraint_with_chain(constraint, depth, policy, &mut chain)
    }

    /// Solves an obligation inside the same bounded deferral tree as the rule
    /// that re-entered it.
    pub(in crate::typecheck) fn solve_constraint_with_chain(
        &mut self,
        constraint: &WantedConstraint,
        depth: SolveDepth,
        policy: UnsolvedPolicy,
        chain: &mut RequeueChain,
    ) -> Option<WantedSolution> {
        if !depth.within_bound() {
            // The search never terminates on this chain: every selected
            // instance's context contains the very constraint being solved, at
            // an unchanging or growing shape. Official `Entailment` raises
            // `PossiblyInfiniteInstance` for exactly this, at its own work
            // bound, so the bound is the diagnostic rather than a silent
            // failure the enclosing boundary would report as missing evidence.
            let rendered = self.display_constraint(constraint.class_id, &constraint.arguments);
            self.state.errors.push(TypeCheckError::new(
                TypeCheckErrorKind::PossiblyInfiniteInstance,
                constraint.span,
                format!("instance search for constraint {rendered} cannot terminate"),
            ));
            return None;
        }
        // Instance contexts are created after the outer wanted-list fixed point.
        // Improve every recursive obligation before exact given lookup or head
        // selection, using the same dependencies as the outer worklist.
        let mut improved = constraint.clone();
        self.improve_one(&mut improved);
        let constraint = &improved;
        let class_id = constraint.class_id;
        let arguments = constraint.arguments.clone();
        let rule = self.registered_primitive_rule(class_id);
        let solves_before_givens = rule
            .as_ref()
            .is_some_and(|rule| rule.evidence.precedes_givens());
        let skips_given_lookup = rule
            .as_ref()
            .is_some_and(|rule| !rule.evidence.accepts_a_given());

        // Relation rules precede ordinary dictionary lookup, as in
        // Entailment.hs:204-223. A checked proof also precedes givens, but its
        // rule composes proof givens itself and a direct dictionary is never its
        // evidence. Reports prefer a matching given so the warning or failure
        // propagates at the enclosing boundary.
        if solves_before_givens {
            match self.solve_primitive_with_chain(constraint, depth, policy, chain) {
                PrimitiveDispatch::Solved(solution)
                | PrimitiveDispatch::Deferred {
                    evidence: Some(solution),
                } => return Some(solution),
                PrimitiveDispatch::Reported => return None,
                PrimitiveDispatch::None | PrimitiveDispatch::Deferred { evidence: None } => {}
            }
            if !skips_given_lookup && let Some(solution) = self.given_solution(constraint, depth) {
                return Some(solution);
            }
        } else {
            if let Some(solution) = self.given_solution(constraint, depth) {
                return Some(solution);
            }
            if is_report_only(class_id) && self.policy_keeps_unsolved(policy, constraint) {
                return None;
            }
        }

        if !solves_before_givens {
            match self.solve_primitive_with_chain(constraint, depth, policy, chain) {
                PrimitiveDispatch::None => {}
                PrimitiveDispatch::Solved(solution) => return Some(solution),
                // The obligation cannot hold: the rule said so under an official
                // code, or the framework unified the rule's decided arguments against
                // the goal's and they disagree, which is the step official solving
                // takes on every dictionary it produces. A second diagnostic here
                // would be the same rejection twice.
                PrimitiveDispatch::Reported => return None,
                // A deferral discharges the obligation only when the rule decided part
                // of it and the re-queued obligations carry the rest. With no evidence
                // there is nothing to keep, so the obligation continues into the
                // ordinary paths and is reported there if nothing supplies it.
                PrimitiveDispatch::Deferred {
                    evidence: Some(solution),
                } => return Some(solution),
                PrimitiveDispatch::Deferred { evidence: None } => {}
            }
        }
        if solves_before_givens
            && skips_given_lookup
            && let Some(solution) = self.superclass_solution(constraint, depth)
        {
            return Some(solution);
        }
        let mut selected = self.select_instance_groups(class_id, &arguments);

        if selected.len() > 1 {
            let rendered = self.display_constraint(class_id, &arguments);
            self.state.errors.push(TypeCheckError::new(
                TypeCheckErrorKind::OverlappingInstances,
                constraint.span,
                format!("overlapping instances for constraint {rendered}"),
            ));
            return None;
        }
        let (instance, mapping) = selected.pop()?;
        let errors_before = self.state.errors.len();
        let mapping = self.instantiate_selected_instance(&instance, &mapping, constraint);
        if self.state.errors.len() != errors_before {
            return None;
        }
        // Selection commits to the first matching head before solving its
        // context. A context failure cannot fall through to another branch.
        if instance.context.is_empty() {
            return Some(WantedSolution::Global(instance.symbol));
        }
        self.solve_instance(&instance, &mapping, constraint, depth, policy, chain)
    }

    /// The evidence a lexical given supplies for `constraint`, or the evidence a
    /// superclass projection from one does.
    fn given_solution(
        &mut self,
        constraint: &WantedConstraint,
        depth: SolveDepth,
    ) -> Option<WantedSolution> {
        for (given, solution) in self.scope.givens.clone() {
            if given.class_id == constraint.class_id
                && self.constraint_arguments_match(&given.arguments, &constraint.arguments)
            {
                return Some(solution);
            }
        }
        self.superclass_solution(constraint, depth)
    }

    /// Derives a wanted superclass constraint from a given subclass dictionary
    /// and its superclass closure.
    fn superclass_solution(
        &mut self,
        wanted: &WantedConstraint,
        depth: SolveDepth,
    ) -> Option<WantedSolution> {
        for (given, solution) in self.scope.givens.clone() {
            if let Some(found) =
                self.superclass_path(given.class_id, &given.arguments, solution, wanted, depth)
            {
                return Some(found);
            }
        }
        None
    }

    fn superclass_path(
        &mut self,
        base_class: hir::TypeId,
        base_arguments: &[InferType],
        base_solution: WantedSolution,
        wanted: &WantedConstraint,
        depth: SolveDepth,
    ) -> Option<WantedSolution> {
        if !depth.within_bound() {
            return None;
        }
        if !self.env.classes.contains_key(&base_class) {
            return None;
        }
        for (field, edge) in self.superclass_constraints(base_class, base_arguments) {
            let parent = self.build_solution_constraint(
                base_class,
                base_arguments.to_vec(),
                wanted.span,
                base_solution.clone(),
            );
            let solution = WantedSolution::Superclass {
                parent: Box::new(parent),
                field,
            };
            if edge.class_id == wanted.class_id
                && self.constraint_arguments_match(&edge.arguments, &wanted.arguments)
            {
                return Some(solution);
            }
            if let Some(found) = self.superclass_path(
                edge.class_id,
                &edge.arguments,
                solution,
                wanted,
                depth.deeper(),
            ) {
                return Some(found);
            }
        }
        None
    }

    /// A given proves only its existing argument types. Entailment must not
    /// choose an unknown wanted argument by unifying it with a dictionary in
    /// scope; functional-dependency improvement owns permitted refinement.
    fn constraint_arguments_match(&self, expected: &[InferType], actual: &[InferType]) -> bool {
        expected.len() == actual.len()
            && expected
                .iter()
                .zip(actual)
                .all(|(expected, actual)| self.infer_types_equal(expected, actual))
    }

    /// Solves one instance's context and, on success, returns the instance
    /// selection with the context dictionaries and the constructor's full
    /// arrow type.
    fn solve_instance(
        &mut self,
        instance: &InstanceInfo,
        mapping: &HashMap<u32, InferType>,
        constraint: &WantedConstraint,
        depth: SolveDepth,
        policy: UnsolvedPolicy,
        chain: &mut RequeueChain,
    ) -> Option<WantedSolution> {
        let mut context = Vec::with_capacity(instance.context.len());
        let mut context_dictionary_types = Vec::with_capacity(instance.context.len());
        for child in &instance.context {
            let arguments = child
                .arguments
                .iter()
                .map(|argument| self.resolve_type(substitute(argument, mapping)))
                .collect::<Vec<_>>();
            let mut wanted = self.build_constraint(child.class_id, arguments, child.span);
            let errors_before = self.state.errors.len();
            let solution = self.solve_constraint_with_chain(&wanted, depth.deeper(), policy, chain);
            if let Some(solution) = solution {
                wanted.solution = Some(solution);
            } else {
                let has_nested_diagnostic = self.state.errors[errors_before..]
                    .iter()
                    .any(|error| error.kind.reports_constraint_failure());
                if !has_nested_diagnostic && self.policy_keeps_unsolved(policy, &wanted) {
                    // The selected instance's dictionary needs this context
                    // dictionary; the declaration can supply it as a generalized
                    // parameter. The stable id lets evidence elaboration read the
                    // Abstracted solution after the root worklist processes it.
                    let id = wanted.id;
                    context.push(id);
                    context_dictionary_types.push(wanted.dictionary_type.clone());
                    self.state.wanted.push(wanted);
                    continue;
                }
                if !has_nested_diagnostic {
                    let rendered = self.display_constraint(child.class_id, &wanted.arguments);
                    self.state.errors.push(TypeCheckError::new(
                        TypeCheckErrorKind::NoInstance,
                        wanted.span,
                        format!("no instance for constraint {rendered}"),
                    ));
                }
                return None;
            }
            let id = wanted.id;
            context.push(id);
            context_dictionary_types.push(wanted.dictionary_type.clone());
            self.state.wanted.push(wanted);
        }
        let result = self.dictionary_type(&ClassConstraint {
            class_id: constraint.class_id,
            arguments: constraint.arguments.clone(),
            span: constraint.span,
        });
        let mut constructor_type = result;
        for child_dictionary_type in context_dictionary_types.iter().rev() {
            constructor_type = arrow(child_dictionary_type.clone(), constructor_type);
        }
        Some(WantedSolution::Instance {
            constructor: instance.symbol,
            constructor_type,
            context,
        })
    }

    /// Freshens a selected instance for this particular use and unifies every
    /// head position with the wanted constraint. Functional dependencies may
    /// let matching choose a branch before all positions are known, so those
    /// positions must be connected to fresh instance variables before solving
    /// the instance context.
    fn instantiate_selected_instance(
        &mut self,
        instance: &InstanceInfo,
        mapping: &HashMap<u32, InferType>,
        constraint: &WantedConstraint,
    ) -> HashMap<u32, InferType> {
        let mut variables = HashSet::new();
        for argument in &instance.head_arguments {
            collect_infer_variables(argument, &mut variables);
        }
        for child in &instance.context {
            for argument in &child.arguments {
                collect_infer_variables(argument, &mut variables);
            }
        }
        // Freshen the whole scope through the shared type/kind operation.
        // Context-only binders and head binders can share a polymorphic kind.
        let mut fresh = self.instantiate_type_variables(variables, &HashMap::new());
        for (variable, actual) in mapping {
            if let Some(variable_type) = fresh.get(variable) {
                let expected_kind = self.kind_of_type(variable_type, constraint.span);
                let actual_kind = self.kind_of_type(actual, constraint.span);
                if let (Some(expected), Some(actual)) = (expected_kind, actual_kind) {
                    self.unify_kind(expected, actual, constraint.span);
                }
            }
            // A matched type can be a scoped rigid variable. Preserve that
            // identity directly rather than binding a fresh outer unknown to it.
            fresh.insert(*variable, actual.clone());
        }
        let mapping = fresh;

        for (head, wanted) in instance.head_arguments.iter().zip(&constraint.arguments) {
            self.unify(substitute(head, &mapping), wanted.clone(), constraint.span);
        }
        mapping
            .into_iter()
            .map(|(variable, ty)| (variable, self.resolve_type(ty)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_instances_preserve_context_only_variable_kinds() {
        let span = TextRange::new(0, 1);
        let module = hir::Module {
            id: hir::ModuleId(0),
            name: "Main".into(),
            externals: Vec::new(),
            imports: Vec::new(),
            exports: None,
            declarations: Vec::new(),
            types: Vec::new(),
            instances: Vec::new(),
            fixities: Vec::new(),
            span,
        };
        let mut checker = Checker::new(
            &module,
            &HashMap::new(),
            TypecheckContext {
                known_types: &[],
                known_values: &[],
                imported_instances: &[],
                module_names: &HashMap::new(),
                checked_kinds: &CheckedKindEnv::default(),
                checked_values: &HashMap::new(),
                checked_instances: &HashMap::new(),
                checked_definitions: &HashMap::new(),
            },
        );
        let InferType::Variable(variable) = checker.fresh() else {
            unreachable!()
        };
        let symbol_kind = Kind::Builtin(hir::BuiltinType::Symbol);
        checker.record_variable_kind(variable, symbol_kind.clone());
        let class = hir::TypeId::new(module.id, 0);
        let instance = InstanceInfo {
            symbol: SymbolId::new(module.id, 0),
            class_id: class,
            chain_id: 0,
            chain_position: 0,
            head_arguments: Vec::new(),
            context: vec![ClassConstraint {
                class_id: class,
                arguments: vec![InferType::Variable(variable)],
                span,
            }],
            instance_variables: HashMap::new(),
            context_parameters: Vec::new(),
        };
        let wanted = checker.build_constraint(class, Vec::new(), span);
        let first = checker.instantiate_selected_instance(&instance, &HashMap::new(), &wanted);
        let second = checker.instantiate_selected_instance(&instance, &HashMap::new(), &wanted);
        assert_ne!(first[&variable], second[&variable]);
        for mapping in [first, second] {
            let InferType::Variable(fresh) = mapping[&variable] else {
                unreachable!()
            };
            let kind = checker.recorded_kind(fresh).unwrap();
            assert_eq!(checker.state.kinds.resolve(kind), symbol_kind);
        }

        // A head binder and a context-only binder must share the same fresh
        // kind scope, including when matching already supplied the head type.
        let InferType::Variable(head) = checker.fresh() else {
            unreachable!()
        };
        let shared_kind = checker.fresh_kind();
        checker.record_variable_kind(head, shared_kind.clone());
        checker.record_variable_kind(variable, shared_kind);
        let mut instance = instance;
        instance.head_arguments = vec![InferType::Variable(head)];
        let int = InferType::Constructor(TypeConstructor::Int);
        let wanted = checker.build_constraint(class, vec![int.clone()], span);
        let mapping = checker.instantiate_selected_instance(
            &instance,
            &HashMap::from([(head, int)]),
            &wanted,
        );
        let InferType::Variable(fresh) = mapping[&variable] else {
            unreachable!()
        };
        let kind = checker.recorded_kind(fresh).unwrap();
        assert_eq!(
            checker.state.kinds.resolve(kind),
            Kind::Builtin(hir::BuiltinType::Type)
        );
        assert!(
            checker.state.errors.is_empty(),
            "{:?}",
            checker.state.errors
        );

        checker.state.level += 1;
        let rigid = checker.fresh();
        let InferType::Variable(rigid_id) = rigid else {
            unreachable!()
        };
        checker.state.rigid.insert(rigid_id);
        checker.state.level -= 1;
        let wanted = checker.build_constraint(class, vec![rigid.clone()], span);
        let mapping = checker.instantiate_selected_instance(
            &instance,
            &HashMap::from([(head, rigid.clone())]),
            &wanted,
        );
        assert_eq!(mapping[&head], rigid);
        assert!(
            checker.state.errors.is_empty(),
            "{:?}",
            checker.state.errors
        );
    }
}
