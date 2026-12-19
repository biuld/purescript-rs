use super::*;

impl Checker<'_> {
    pub(super) fn constructor_kind(
        &mut self,
        id: TypeId,
        span: TextRange,
    ) -> Result<Kind, SemanticKindError> {
        if let Some(kind) = self.constructors.get(&id) {
            return Ok(kind.clone());
        }
        let (scheme, local) = match self.context {
            Context::Checked(environment) => {
                if environment.synonyms.contains_key(&id) {
                    return Err(malformed(
                        span,
                        "semantic type contains an unexpanded synonym",
                    ));
                }
                (environment.kind_scheme(id), false)
            }
            Context::Source { schemes, local } => (schemes.get(&id), local.contains_key(&id)),
        };
        let scheme = scheme
            .ok_or_else(|| malformed(span, "semantic constructor has no checked kind").context())?;
        let mut bound = HashSet::new();
        for binder in &scheme.binders {
            if !bound.insert(binder.variable) {
                return Err(
                    malformed(span, "checked kind scheme repeats a binder identity").context(),
                );
            }
        }
        if scheme.variables.iter().any(|id| !bound.contains(id)) {
            return Err(malformed(span, "checked kind scheme lacks a parameter sort").context());
        }
        let mut kind = scheme.kind.clone();
        for binder in scheme.binders.iter().rev() {
            kind = Kind::ForAll {
                variable: binder.variable,
                visible: false,
                kind: Box::new(binder.kind.clone()),
                body: Box::new(kind),
            };
        }
        // Close a complete lexical template, without reading producer numbers
        // through consumer solutions. Missing/free metadata is a context error.
        let kind = if local {
            kind
        } else {
            let instance = self
                .state
                .instantiate_scheme(&crate::KindScheme::monomorphic(kind))
                .map_err(|_| {
                    malformed(
                        span,
                        "checked constructor kind has an unquantified variable",
                    )
                    .context()
                })?;
            instance.kind
        };
        if !self.checking_constructors.insert(id) {
            return Err(malformed(span, "cyclic constructor-kind metadata").context());
        }
        let result = self
            .check_type_term(&kind, span)
            .map_err(SemanticKindError::context);
        self.checking_constructors.remove(&id);
        let kind = result?;
        self.constructors.insert(id, kind.clone());
        Ok(kind)
    }
}
