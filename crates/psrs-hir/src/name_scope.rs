use crate::{BuiltinType, Intrinsic, ModuleId, SymbolId, TypeId, TypeReference};

/// The namespace in which a source name is introduced and selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Namespace {
    Value,
    Constructor,
    Type,
    Class,
    ValueOperator,
    TypeOperator,
}

/// Identity selected by resolution. Operator aliases retain their target's
/// identity; their own defining origin is a separate fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResolvedName {
    Value(SymbolId),
    Constructor(SymbolId),
    Type(TypeReference),
    Class(TypeId),
    ValueOperator(SymbolId),
    TypeOperator(TypeReference),
}

impl ResolvedName {
    pub fn namespace(self) -> Namespace {
        match self {
            Self::Value(_) => Namespace::Value,
            Self::Constructor(_) => Namespace::Constructor,
            Self::Type(_) => Namespace::Type,
            Self::Class(_) => Namespace::Class,
            Self::ValueOperator(_) => Namespace::ValueOperator,
            Self::TypeOperator(_) => Namespace::TypeOperator,
        }
    }
}

/// Canonical defining origin, preserved independently of a use's introducing
/// module and of an alias's target. Virtual modules share a ModuleId, so their
/// validated compiler-interface keys must remain distinct. Builtins and raw
/// intrinsics explicitly represent target primitives with no source declaration.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum DefinitionOrigin {
    Source(ModuleId),
    CompilerModule(String),
    BuiltinType(BuiltinType),
    Intrinsic(Intrinsic),
}
