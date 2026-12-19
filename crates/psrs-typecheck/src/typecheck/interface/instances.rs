use super::*;
use crate::typecheck::classes::{collect_infer_variables, flatten_instance_type};

impl Checker {
    /// Freeze the producer's solved semantic head and context, not its erased
    /// dictionary shape or the original declaration's wildcard syntax.
    pub(in crate::typecheck) fn freeze_instance_interfaces(
        &mut self,
        module: &hir::Module,
    ) -> HashMap<SymbolId, CheckedInstanceSignature> {
        let mut result = HashMap::new();
        for source in &module.instances {
            if module
                .exports
                .as_ref()
                .is_some_and(|e| !e.instances.iter().any(|i| i.symbol == source.symbol))
            {
                continue;
            }
            let Some(info) = self
                .env
                .instances
                .iter()
                .find(|i| i.symbol == source.symbol)
                .cloned()
            else {
                self.invalid_interface::<()>(
                    source.span,
                    "checked instance has no recorded semantic head",
                );
                continue;
            };
            if self.env.checked_kinds.kind_scheme(info.class_id).is_none() {
                self.invalid_interface::<()>(
                    source.span,
                    "checked instance class has no checked kind scheme",
                );
                continue;
            }
            let mut ty = info.head_arguments.into_iter().fold(
                InferType::Constructor(TypeConstructor::User(info.class_id)),
                |head, argument| InferType::Application(Box::new(head), Box::new(argument)),
            );
            if !info.context.is_empty() {
                ty = InferType::Constrained {
                    constraints: info.context,
                    body: Box::new(ty),
                };
            }
            ty = self.resolve_type(ty);
            // A top-level instance owns its free head/context variables.
            // The shared traversal excludes lexical binders nested in fields.
            let mut variables = HashSet::new();
            collect_infer_variables(&ty, &mut variables);
            if !variables.is_empty() {
                let mut variables = variables.into_iter().collect::<Vec<_>>();
                variables.sort_unstable();
                ty = InferType::ForAll {
                    visible: vec![false; variables.len()],
                    variables,
                    body: Box::new(ty),
                };
            }
            match self.freeze_type_scheme(ty, source.span) {
                Ok(scheme) => {
                    result.insert(
                        source.symbol,
                        CheckedInstanceSignature {
                            source_span: source.span,
                            scheme,
                        },
                    );
                }
                Err(error) => self.state.errors.push(error),
            }
        }
        result
    }

    /// Open all head/context binders together into one fresh consumer scope.
    pub(in crate::typecheck) fn open_checked_instance(
        &mut self,
        signature: &CheckedInstanceSignature,
        class_id: hir::TypeId,
        arity: usize,
    ) -> Option<(Vec<InferType>, Vec<ClassConstraint>)> {
        let span = signature.source_span;
        let mut ty = self.open_type_scheme(&signature.scheme, span)?;
        while let InferType::ForAll { body, .. } = ty {
            ty = *body;
        }
        let (context, head) = match ty {
            InferType::Constrained { constraints, body } => (constraints, *body),
            ty => (Vec::new(), ty),
        };
        let (constructor, arguments) = flatten_instance_type(&head);
        if !matches!(constructor, InferType::Constructor(TypeConstructor::User(id)) if *id == class_id)
            || arguments.len() != arity
        {
            return self.invalid_interface(
                span,
                "checked instance head disagrees with its resolved class",
            );
        }
        Some((arguments, context))
    }
}
