use super::*;
use crate::scope::ScopedName;
use psrs_hir::Namespace;

impl Resolver {
    fn validate_reference_namespace(
        &mut self,
        namespace: Namespace,
        span: TextRange,
    ) -> Option<()> {
        if matches!(
            namespace,
            Namespace::Type | Namespace::Class | Namespace::TypeOperator
        ) {
            return Some(());
        }
        self.errors.push(crate::resolver::ResolveError::invalid_hir(
            span,
            "a type-reference query requires a type, class, or type-operator namespace",
        ));
        None
    }

    pub(in crate::resolver) fn lookup_type_name(
        &mut self,
        text: &str,
        span: TextRange,
    ) -> Option<TypeReference> {
        self.lookup_reference(Namespace::Type, text, span)
    }

    pub(in crate::resolver) fn lookup_reference(
        &mut self,
        namespace: Namespace,
        text: &str,
        span: TextRange,
    ) -> Option<TypeReference> {
        self.validate_reference_namespace(namespace, span)?;
        let key = ScopedName::unqualified(namespace, text);
        if namespace == Namespace::Type
            && text == "Unit"
            && !self
                .imports
                .iter()
                .any(|import| import.module_name == "Prim")
            && matches!(
                self.module_scope.select(&key),
                crate::scope::Selection::Missing
            )
        {
            return Some(TypeReference::Builtin(hir::BuiltinType::Unit));
        }
        self.selected_reference(&key, span)
    }

    fn selected_reference(&mut self, key: &ScopedName, span: TextRange) -> Option<TypeReference> {
        let entry = self.select_scope(
            key,
            span,
            if key.namespace == Namespace::Class {
                ResolveErrorKind::UnknownName
            } else {
                ResolveErrorKind::UnknownTypeName
            },
        )?;
        match entry.member {
            hir::ResolvedName::Type(reference) | hir::ResolvedName::TypeOperator(reference) => {
                Some(reference)
            }
            hir::ResolvedName::Class(id) => Some(TypeReference::Named(id)),
            _ => unreachable!("type scope keys select type identities"),
        }
    }

    pub(in crate::resolver) fn lookup_qualified_type(
        &mut self,
        text: &str,
        qualifier: &str,
        member: &str,
        span: TextRange,
    ) -> Option<TypeReference> {
        self.lookup_qualified_reference(Namespace::Type, text, qualifier, member, span)
    }

    pub(in crate::resolver) fn lookup_qualified_reference(
        &mut self,
        namespace: Namespace,
        text: &str,
        qualifier: &str,
        member: &str,
        span: TextRange,
    ) -> Option<TypeReference> {
        self.validate_reference_namespace(namespace, span)?;
        let key = ScopedName {
            namespace,
            qualifier: Some(qualifier.into()),
            name: member.into(),
        };
        let _ = text;
        self.selected_reference(&key, span)
    }
}
