use super::*;
use psrs_hir::Namespace;

impl Resolver {
    /// Constraint and instance heads select a class; their arguments remain
    /// ordinary types. This same operation also owns superclass constraints.
    pub(in crate::resolver) fn resolve_constraint(
        &mut self,
        expression: ast::Type,
    ) -> Option<HirType> {
        let span = expression.span;
        let kind = match expression.kind {
            ast::TypeKind::Application(head, argument) => HirTypeKind::Application(
                Box::new(self.resolve_constraint(*head)?),
                Box::new(self.resolve_type(*argument)?),
            ),
            ast::TypeKind::Name(name) => {
                let reference = if let Some((qualifier, member)) = split_qualified(&name.text) {
                    self.lookup_qualified_reference(
                        Namespace::Class,
                        &name.text,
                        qualifier,
                        member,
                        name.span,
                    )?
                } else {
                    self.lookup_reference(Namespace::Class, &name.text, name.span)?
                };
                self.type_reference_kind(reference)
            }
            ast::TypeKind::Kinded { expression, kind } => HirTypeKind::Kinded {
                expression: Box::new(self.resolve_constraint(*expression)?),
                kind: Box::new(self.resolve_type(*kind)?),
            },
            _ => {
                self.errors.push(super::super::ResolveError::invalid_hir(
                    span,
                    "a constraint head must name a class",
                ));
                return None;
            }
        };
        Some(HirType { kind, span })
    }
}
