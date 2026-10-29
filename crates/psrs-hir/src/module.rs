use super::{SymbolId, TypeReference};
use psrs_span::TextRange;

/// A value introduced into a module's scope by an import declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedSymbol {
    pub defined_in: super::DefinitionOrigin,
    pub namespace: super::Namespace,
    /// The symbol as declared in the imported module.
    pub symbol: SymbolId,
    /// The name used to reference the symbol inside the importing module.
    pub local_name: String,
    /// The name the symbol has in its declaring module.
    pub external_name: String,
    pub span: TextRange,
}

impl ImportedSymbol {
    pub(crate) fn has_valid_namespace(&self) -> bool {
        matches!(
            self.namespace,
            super::Namespace::Value
                | super::Namespace::Constructor
                | super::Namespace::ValueOperator
        )
    }
}

/// A type, class, or synonym introduced into a module's scope by an import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedType {
    pub defined_in: super::DefinitionOrigin,
    /// The compiler primitive or declaration as exposed by the imported module.
    pub reference: TypeReference,
    /// The name used to reference the type inside the importing module.
    pub name: String,
    pub span: TextRange,
    /// Whether the imported type is an opaque `foreign import data` declaration.
    /// Importers must keep that nominal identity; the declaring module is not
    /// consulted again when a signature mentions the type.
    pub opaque: bool,
    /// The exposed namespace: ordinary type, class, or type operator.
    pub namespace: super::Namespace,
    /// Data constructors brought in with this type. A `module` re-export
    /// publishes these, so `Ordering(..)` stays available through `Data.Ord`.
    pub constructors: Vec<(String, SymbolId)>,
}

impl ImportedType {
    pub(crate) fn has_valid_namespace(&self) -> bool {
        match self.namespace {
            super::Namespace::Type => true,
            super::Namespace::Class => {
                matches!(self.reference, TypeReference::Named(_)) && self.constructors.is_empty()
            }
            super::Namespace::TypeOperator => self.constructors.is_empty(),
            _ => false,
        }
    }
}

/// A resolved import declaration. The imported module is identified by ID and
/// the names it contributes are enumerated so name resolution and the HIR
/// verifier do not need the module graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import {
    pub module: super::ModuleId,
    pub module_name: String,
    pub alias: Option<String>,
    pub kind: ImportKind,
    pub symbols: Vec<ImportedSymbol>,
    pub types: Vec<ImportedType>,
    pub fixities: Vec<Fixity>,
    pub span: TextRange,
}

/// Source import form, retained independently of the selected members. An open
/// and an explicit import can enumerate exactly the same declarations while
/// participating differently in scope conflict resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportKind {
    Implicit,
    Explicit,
    Hiding,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixityNamespace {
    Value,
    Type,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Associativity {
    Left,
    Right,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixityTarget {
    Value(SymbolId),
    Type(TypeReference),
}

/// A fixity alias resolved to the declaration it names. Operator spellings
/// remain separate from declaration names because several spellings can refer
/// to one value or type with different fixities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fixity {
    /// The operator alias declaration's origin, independent of its target.
    /// Reexports preserve this origin rather than adopting the facade module.
    pub defined_in: super::DefinitionOrigin,
    pub namespace: FixityNamespace,
    pub operator: String,
    pub target_name: String,
    pub target: FixityTarget,
    pub associativity: Associativity,
    pub precedence: u32,
    pub span: TextRange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportedOperator {
    pub defined_in: super::DefinitionOrigin,
    pub symbol: SymbolId,
    pub name: String,
    pub target_name: String,
    pub span: TextRange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportedTypeOperator {
    pub defined_in: super::DefinitionOrigin,
    pub reference: TypeReference,
    pub name: String,
    pub target_name: String,
    pub span: TextRange,
}

/// A value re-exported by a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportedSymbol {
    pub defined_in: super::DefinitionOrigin,
    pub namespace: super::Namespace,
    pub symbol: SymbolId,
    pub name: String,
    pub span: TextRange,
}

/// A type, synonym, or class re-exported by a module. `constructors` is `None`
/// when the type is exported without any of its data constructors; `Some` lists
/// exactly the exported constructors, which may be empty for `T()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportedType {
    pub defined_in: super::DefinitionOrigin,
    pub reference: TypeReference,
    pub name: String,
    pub name_span: TextRange,
    pub constructors: Option<Vec<SymbolId>>,
    pub is_class: bool,
    /// Whether this export is an opaque `foreign import data` type. Re-exports
    /// keep the flag so a later importer still treats the type as opaque.
    pub opaque: bool,
}

/// An instance made visible by the module's implicit instance export rule.
/// Instances are not selected by import lists; a consumer imports all visible
/// instances from each module in its dependency closure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportedInstance {
    pub symbol: SymbolId,
    pub name: String,
    pub name_span: TextRange,
}

/// A resolved explicit export list. The absence of a list means the module
/// exports every declaration it defines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportList {
    pub values: Vec<ExportedSymbol>,
    pub operators: Vec<ExportedOperator>,
    pub types: Vec<ExportedType>,
    pub type_operators: Vec<ExportedTypeOperator>,
    pub instances: Vec<ExportedInstance>,
    pub span: TextRange,
}

impl super::Module {
    /// Retrieves metadata for an already selected exported alias. This matches
    /// declared identity and origin; it does not perform source scope selection.
    pub fn exported_fixity(
        &self,
        namespace: FixityNamespace,
        operator: &str,
        target: FixityTarget,
        defined_in: &super::DefinitionOrigin,
    ) -> Option<&Fixity> {
        self.fixities
            .iter()
            .chain(self.imports.iter().flat_map(|import| &import.fixities))
            .find(|fixity| {
                fixity.namespace == namespace
                    && fixity.operator == operator
                    && fixity.target == target
                    && &fixity.defined_in == defined_in
            })
    }

    pub(crate) fn verify_fixity_origins(&self) -> Vec<super::VerifyError> {
        let mut errors: Vec<_> = self
            .fixities
            .iter()
            .filter_map(|fixity| {
                (fixity.defined_in != super::DefinitionOrigin::Source(self.id)).then_some(
                    super::VerifyError {
                        span: fixity.span,
                        message: "local fixity alias belongs to a different defining origin",
                    },
                )
            })
            .collect();
        if let Some(exports) = &self.exports {
            let aliases = exports
                .operators
                .iter()
                .map(|operator| {
                    (
                        FixityNamespace::Value,
                        operator.name.as_str(),
                        FixityTarget::Value(operator.symbol),
                        &operator.defined_in,
                        operator.span,
                    )
                })
                .chain(exports.type_operators.iter().map(|operator| {
                    (
                        FixityNamespace::Type,
                        operator.name.as_str(),
                        FixityTarget::Type(operator.reference),
                        &operator.defined_in,
                        operator.span,
                    )
                }));
            for (namespace, name, target, origin, span) in aliases {
                if self
                    .exported_fixity(namespace, name, target, origin)
                    .is_none()
                {
                    errors.push(super::VerifyError {
                        span,
                        message: "exported alias is missing its defining fixity metadata",
                    });
                }
            }
        }
        errors
    }
}
