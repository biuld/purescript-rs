//! Standalone signature binders that scope over a type definition.

use super::*;

/// Only leading binders of data, newtype and synonym signatures scope over
/// their definitions. Nested quantifiers remain local to the signature. Class
/// signatures do not introduce source variables into member signatures.
pub(super) fn scoped_parameters(declaration: &hir::TypeDeclaration) -> Vec<&hir::TypeParameter> {
    if !matches!(
        declaration.kind,
        TypeDeclarationKind::Data | TypeDeclarationKind::Newtype | TypeDeclarationKind::TypeSynonym
    ) {
        return Vec::new();
    }
    let mut parameters = Vec::new();
    let mut body = declaration.declared_kind.as_ref();
    while let Some(hir::Type {
        kind: TypeKind::Forall {
            variables,
            body: inner,
        },
        ..
    }) = body
    {
        parameters.extend(variables);
        body = Some(inner);
    }
    parameters
}

impl Checker<'_> {
    pub(super) fn declaration_kind_scope(
        &mut self,
        declaration: &hir::TypeDeclaration,
        scheme: &KindScheme,
    ) -> TypeScope {
        let mut scope = HashMap::new();
        for (index, parameter) in scoped_parameters(declaration).into_iter().enumerate() {
            let sort = scheme.variables.get(index).and_then(|variable| {
                scheme
                    .binders
                    .iter()
                    .find(|binder| binder.variable == *variable)
            });
            if let Some(binder) = sort {
                scope.insert(
                    parameter.name.clone(),
                    crate::KindedType {
                        ty: Kind::Variable(binder.variable),
                        kind: self.state.resolve(binder.kind.clone()),
                    },
                );
            } else {
                self.report_about(
                    declaration.id,
                    "InvalidHir",
                    parameter.name_span,
                    "standalone kind binder has no checked sort",
                );
            }
        }
        scope
    }
}
