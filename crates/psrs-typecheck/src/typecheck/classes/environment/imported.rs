use super::*;

impl Checker {
    pub(super) fn record_checked_instance(
        &mut self,
        source: &hir::InstanceDeclaration,
        signature: &CheckedInstanceSignature,
    ) {
        let Some(arity) = self
            .env
            .classes
            .get(&source.class_id)
            .map(|c| c.parameters.len())
        else {
            self.state.errors.push(TypeCheckError::new(
                TypeCheckErrorKind::InvalidHir,
                source.span,
                "checked imported instance names an unavailable class",
            ));
            return;
        };
        let Some((head_arguments, context)) =
            self.open_checked_instance(signature, source.class_id, arity)
        else {
            return;
        };
        self.env.instances.push(InstanceInfo {
            symbol: source.symbol,
            class_id: source.class_id,
            chain_id: source.chain_id,
            chain_position: source.chain_position,
            head_arguments,
            context,
            // Names and local dictionary parameters are needed only when
            // checking this producer's method bodies. Imported matching uses
            // the closed head/context's shared fresh variable identities.
            instance_variables: HashMap::new(),
            context_parameters: Vec::new(),
        });
    }
}
