use super::*;

impl Checker<'_> {
    pub(super) fn infer(
        &mut self,
        term: &Kind,
        span: TextRange,
    ) -> Result<Kind, SemanticKindError> {
        Ok(self.elaborate(term, span)?.kind)
    }

    pub(super) fn infer_variable(
        &mut self,
        id: u32,
        span: TextRange,
    ) -> Result<Kind, SemanticKindError> {
        self.state
            .validate_variables(&Kind::Variable(id), span)
            .map_err(SemanticKindError::InvalidContext)?;
        let kind = self
            .state
            .variable_kind(id)
            .ok_or_else(|| malformed(span, "semantic variable has no recorded kind").context())?;
        if !self.checking_variables.insert(id) {
            return Err(malformed(span, "cyclic variable-kind metadata").context());
        }
        let result = (|| {
            self.expect_type(&kind, span)
                .map_err(SemanticKindError::context)?;
            let value = self.state.resolve(Kind::Variable(id));
            if value != Kind::Variable(id) {
                let actual = self.infer(&value, span)?;
                self.state.unify(actual, kind.clone(), span)?;
            }
            Ok(self.state.resolve(kind))
        })();
        self.checking_variables.remove(&id);
        result
    }
}
