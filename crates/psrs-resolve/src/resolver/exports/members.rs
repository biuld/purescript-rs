use super::{ResolveErrorKind, ast, hir};
use crate::resolver::names::Resolver;
use psrs_hir::{ExportedType, SymbolId, TypeReference};

impl Resolver {
    pub(super) fn export_members(
        &mut self,
        declaration: Option<&hir::TypeDeclaration>,
        members: Option<&ast::TypeMembers>,
    ) -> Option<Vec<SymbolId>> {
        let members = members?;
        let declaration = declaration?;
        if members.all {
            return Some(
                declaration
                    .constructors
                    .iter()
                    .map(|constructor| constructor.symbol)
                    .collect(),
            );
        }
        // `Format()` exports the type and none of its constructors.
        if members.names.is_empty() {
            return Some(Vec::new());
        }
        let mut symbols = Vec::new();
        for member in &members.names {
            match declaration
                .constructors
                .iter()
                .find(|constructor| constructor.name == member.text)
            {
                Some(constructor) => symbols.push(constructor.symbol),
                None => self.report(
                    ResolveErrorKind::UnknownExportDataConstructor,
                    member.text.clone(),
                    member.span,
                ),
            }
        }
        Some(symbols)
    }

    /// Completeness belongs to the merged export, not an individual reference:
    /// `T(A), T(B)` may jointly expose all constructors of `T`.
    pub(super) fn check_constructor_exports(
        &mut self,
        declarations: &[hir::TypeDeclaration],
        exports: &[ExportedType],
    ) {
        for exported in exports {
            let Some(constructors) = &exported.constructors else {
                continue;
            };
            if constructors.is_empty() {
                continue;
            }
            let Some(declaration) = declarations
                .iter()
                .find(|declaration| exported.reference == TypeReference::Named(declaration.id))
            else {
                continue;
            };
            if declaration
                .constructors
                .iter()
                .any(|constructor| !constructors.contains(&constructor.symbol))
            {
                self.report(
                    ResolveErrorKind::TransitiveDctorExportError,
                    exported.name.clone(),
                    exported.name_span,
                );
            }
        }
    }
}
