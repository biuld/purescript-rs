//! Check provisional kind values before quantifying unsolved sort variables.

use super::*;

impl Checker<'_> {
    pub(super) fn refine_kind_templates(&mut self) -> Vec<TypeId> {
        let mut rejected = Vec::new();
        let declarations = self.modules.iter().flat_map(|module| &module.types);
        for declaration in declarations {
            let Some(scheme) = self.schemes.get(&declaration.id).cloned() else {
                continue;
            };
            match crate::semantic::elaborate::elaborate_source_kind(
                &mut self.state,
                &scheme.kind,
                &self.schemes,
                &self.declaring,
                declaration.span,
            ) {
                Ok(kind) => {
                    self.schemes.get_mut(&declaration.id).unwrap().kind = kind;
                }
                Err(error) => {
                    let cause = error.cause();
                    let code = match error {
                        crate::SemanticKindError::InvalidContext(_) => "InvalidHir",
                        crate::SemanticKindError::Kind(_) => cause.code,
                    };
                    self.report_about(declaration.id, code, cause.span, cause.message);
                    self.schemes.remove(&declaration.id);
                    rejected.push(declaration.id);
                }
            }
        }
        rejected
    }
}
