use super::names::PRIM_TYPES;
use crate::scope::ScopedName;
use psrs_hir::Namespace;
use psrs_hir::{self as hir, Intrinsic, SymbolId, TypeId, TypeReference};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ValueDefinition {
    pub(super) symbol: SymbolId,
    pub(super) namespace: Namespace,
    pub(super) defined_in: hir::DefinitionOrigin,
}

/// Canonical type identity and defining origin exposed by an interface.
/// Keeping these together prevents facades from adopting declaration ownership.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TypeDefinition {
    pub(super) reference: TypeReference,
    pub(super) defined_in: hir::DefinitionOrigin,
}

/// The namespaces a resolved module exposes to its importers.
#[derive(Clone)]
pub(super) struct Interface {
    pub(super) values: HashMap<String, ValueDefinition>,
    pub(super) types: HashMap<ScopedName, TypeDefinition>,
    pub(super) value_fixities: HashMap<String, hir::Fixity>,
    pub(super) type_fixities: HashMap<String, hir::Fixity>,
    /// Exported data constructors per type name.
    pub(super) constructors: HashMap<String, Vec<(String, SymbolId)>>,
    /// Exported class members per class name.
    pub(super) class_members: HashMap<String, Vec<(String, SymbolId)>>,
    /// Exported opaque foreign data types.
    pub(super) opaque: HashSet<TypeId>,
}

impl Interface {
    pub(super) fn primitive_module(name: &str) -> Option<Self> {
        let mut interface = Self {
            values: HashMap::new(),
            types: HashMap::new(),
            value_fixities: HashMap::new(),
            type_fixities: HashMap::new(),
            constructors: HashMap::new(),
            class_members: HashMap::new(),
            opaque: HashSet::new(),
        };
        let registered = hir::compiler_interface(name)
            .filter(|entry| entry.implementation == hir::InterfaceImplementation::Compiler);
        if let Some(registered) = registered {
            for &(name, intrinsic) in registered.values {
                interface.values.insert(
                    name.into(),
                    ValueDefinition {
                        symbol: intrinsic.symbol(),
                        namespace: Namespace::Value,
                        defined_in: hir::DefinitionOrigin::CompilerModule(registered.module.into()),
                    },
                );
            }
            for entry in registered.types {
                interface.types.insert(
                    ScopedName::unqualified(entry.namespace, entry.name),
                    TypeDefinition {
                        reference: TypeReference::Named(entry.id),
                        defined_in: hir::DefinitionOrigin::CompilerModule(entry.defined_in.into()),
                    },
                );
                if entry.namespace == Namespace::Class {
                    interface
                        .class_members
                        .insert(entry.name.into(), Vec::new());
                }
            }
        }

        match name {
            "Prim" => {
                for &(member, builtin) in &PRIM_TYPES {
                    interface.types.insert(
                        ScopedName::unqualified(Namespace::Type, member),
                        TypeDefinition {
                            reference: TypeReference::Builtin(builtin),
                            defined_in: hir::DefinitionOrigin::BuiltinType(builtin),
                        },
                    );
                }
                // `undefined` is the one value the official root `Prim` module
                // exports. It has no runtime representation yet, so the stages
                // that would have to choose one report it.
                interface.values.insert(
                    "undefined".to_owned(),
                    ValueDefinition {
                        symbol: Intrinsic::Undefined.symbol(),
                        namespace: Namespace::Value,
                        defined_in: hir::DefinitionOrigin::CompilerModule("Prim".into()),
                    },
                );
            }
            _ if registered.is_none()
                && name != "Prim.Coerce"
                && !hir::primitive_type_declarations()
                    .iter()
                    .any(|(owner, _)| *owner == name) =>
            {
                return None;
            }
            _ => {}
        }
        for (owner, declaration) in hir::primitive_type_declarations() {
            if owner == name {
                for &namespace in hir::primitive_export_namespaces(&declaration) {
                    interface.types.insert(
                        ScopedName::unqualified(namespace, declaration.name.clone()),
                        TypeDefinition {
                            reference: TypeReference::Named(declaration.id),
                            defined_in: hir::DefinitionOrigin::CompilerModule(owner.into()),
                        },
                    );
                }
                if declaration.kind == hir::TypeDeclarationKind::Class {
                    interface
                        .class_members
                        .insert(declaration.name.clone(), Vec::new());
                }
            }
        }
        Some(interface)
    }

    pub(super) fn from_module(module: &hir::Module) -> Self {
        let mut values = HashMap::new();
        let mut types = HashMap::new();
        let mut value_fixities = HashMap::new();
        let mut type_fixities = HashMap::new();
        let mut constructors = HashMap::new();
        let mut class_members = HashMap::new();
        let mut opaque = HashSet::new();
        match &module.exports {
            Some(exports) => {
                for value in &exports.values {
                    values.insert(
                        value.name.clone(),
                        ValueDefinition {
                            symbol: value.symbol,
                            namespace: value.namespace,
                            defined_in: value.defined_in.clone(),
                        },
                    );
                }
                for operator in &exports.operators {
                    values.insert(
                        operator.name.clone(),
                        ValueDefinition {
                            symbol: operator.symbol,
                            namespace: Namespace::ValueOperator,
                            defined_in: operator.defined_in.clone(),
                        },
                    );
                    if let Some(fixity) = module
                        .exported_fixity(
                            hir::FixityNamespace::Value,
                            &operator.name,
                            hir::FixityTarget::Value(operator.symbol),
                            &operator.defined_in,
                        )
                        .cloned()
                    {
                        value_fixities.insert(operator.name.clone(), fixity);
                    }
                }
                let declarations = module
                    .types
                    .iter()
                    .map(|declaration| (declaration.id, declaration))
                    .collect::<HashMap<_, _>>();
                for exported in &exports.types {
                    types.insert(
                        ScopedName::unqualified(
                            if exported.is_class {
                                Namespace::Class
                            } else {
                                Namespace::Type
                            },
                            exported.name.clone(),
                        ),
                        TypeDefinition {
                            reference: exported.reference,
                            defined_in: exported.defined_in.clone(),
                        },
                    );
                    if exported.is_class {
                        class_members.insert(exported.name.clone(), Vec::new());
                    }
                    let TypeReference::Named(id) = exported.reference else {
                        continue;
                    };
                    if exported.opaque {
                        opaque.insert(id);
                    }
                    let Some(declaration) = declarations.get(&id).copied() else {
                        continue;
                    };
                    if let Some(symbols) = &exported.constructors {
                        let mut members = Vec::new();
                        for symbol in symbols {
                            if let Some(constructor) = declaration
                                .constructors
                                .iter()
                                .find(|constructor| constructor.symbol == *symbol)
                            {
                                values
                                    .entry(constructor.name.clone())
                                    .or_insert(ValueDefinition {
                                        symbol: constructor.symbol,
                                        namespace: Namespace::Constructor,
                                        defined_in: hir::DefinitionOrigin::Source(module.id),
                                    });
                                members.push((constructor.name.clone(), constructor.symbol));
                            }
                        }
                        constructors.insert(exported.name.clone(), members);
                    }
                    if exported.is_class {
                        let members: Vec<(String, SymbolId)> = declaration
                            .members
                            .iter()
                            .filter(|member| {
                                values
                                    .values()
                                    .any(|definition| definition.symbol == member.symbol)
                            })
                            .map(|member| (member.name.clone(), member.symbol))
                            .collect();
                        class_members.insert(exported.name.clone(), members);
                    }
                }
                for exported in &exports.types {
                    let TypeReference::Named(id) = exported.reference else {
                        continue;
                    };
                    if declarations.contains_key(&id) {
                        continue;
                    }
                    let Some(symbols) = &exported.constructors else {
                        continue;
                    };
                    let mut members = Vec::new();
                    for symbol in symbols {
                        let Some(value) =
                            exports.values.iter().find(|value| value.symbol == *symbol)
                        else {
                            continue;
                        };
                        values.entry(value.name.clone()).or_insert(ValueDefinition {
                            symbol: *symbol,
                            namespace: value.namespace,
                            defined_in: value.defined_in.clone(),
                        });
                        members.push((value.name.clone(), *symbol));
                    }
                    constructors.insert(exported.name.clone(), members);
                }
                for operator in &exports.type_operators {
                    types.insert(
                        ScopedName::unqualified(Namespace::TypeOperator, operator.name.clone()),
                        TypeDefinition {
                            reference: operator.reference,
                            defined_in: operator.defined_in.clone(),
                        },
                    );
                    if let Some(fixity) = module
                        .exported_fixity(
                            hir::FixityNamespace::Type,
                            &operator.name,
                            hir::FixityTarget::Type(operator.reference),
                            &operator.defined_in,
                        )
                        .cloned()
                    {
                        type_fixities.insert(operator.name.clone(), fixity);
                    }
                }
            }
            None => {
                return Self::local(
                    module.id,
                    &module.declarations,
                    &module.externals,
                    &module.types,
                    &module.fixities,
                );
            }
        }

        Self {
            values,
            types,
            value_fixities,
            type_fixities,
            constructors,
            class_members,
            opaque,
        }
    }
    /// Builds the complete interface owned by local declarations, independently
    /// of the module's export list and of the identities targeted by aliases.
    pub(super) fn local(
        module_id: hir::ModuleId,
        declarations: &[hir::Declaration],
        externals: &[hir::ExternalSymbol],
        local_types: &[hir::TypeDeclaration],
        fixities: &[hir::Fixity],
    ) -> Self {
        let mut values = HashMap::new();
        let mut types = HashMap::new();
        let mut value_fixities = HashMap::new();
        let mut type_fixities = HashMap::new();
        let mut constructors = HashMap::new();
        let mut class_members = HashMap::new();
        let mut opaque = HashSet::new();
        for declaration in declarations {
            values.insert(
                declaration.name.clone(),
                ValueDefinition {
                    symbol: declaration.symbol,
                    namespace: Namespace::Value,
                    defined_in: hir::DefinitionOrigin::Source(module_id),
                },
            );
        }
        for external in externals {
            if external.kind.requires_checked_signature() {
                values.insert(
                    external.name.clone(),
                    ValueDefinition {
                        symbol: external.symbol,
                        namespace: Namespace::Value,
                        defined_in: hir::DefinitionOrigin::Source(module_id),
                    },
                );
            }
        }
        for declaration in local_types {
            types.insert(
                ScopedName::unqualified(
                    if declaration.kind == hir::TypeDeclarationKind::Class {
                        Namespace::Class
                    } else {
                        Namespace::Type
                    },
                    declaration.name.clone(),
                ),
                TypeDefinition {
                    reference: TypeReference::Named(declaration.id),
                    defined_in: hir::DefinitionOrigin::Source(module_id),
                },
            );
            if declaration.kind == hir::TypeDeclarationKind::Foreign {
                opaque.insert(declaration.id);
            }
            if declaration.kind == hir::TypeDeclarationKind::Class {
                class_members.insert(declaration.name.clone(), Vec::new());
            }
            for constructor in &declaration.constructors {
                values.insert(
                    constructor.name.clone(),
                    ValueDefinition {
                        symbol: constructor.symbol,
                        namespace: Namespace::Constructor,
                        defined_in: hir::DefinitionOrigin::Source(module_id),
                    },
                );
                constructors
                    .entry(declaration.name.clone())
                    .or_insert_with(Vec::new)
                    .push((constructor.name.clone(), constructor.symbol));
            }
            for member in &declaration.members {
                values.insert(
                    member.name.clone(),
                    ValueDefinition {
                        symbol: member.symbol,
                        namespace: Namespace::Value,
                        defined_in: hir::DefinitionOrigin::Source(module_id),
                    },
                );
                class_members
                    .entry(declaration.name.clone())
                    .or_insert_with(Vec::new)
                    .push((member.name.clone(), member.symbol));
            }
        }
        for fixity in fixities {
            match fixity.namespace {
                hir::FixityNamespace::Value => {
                    if let hir::FixityTarget::Value(symbol) = fixity.target {
                        values.insert(
                            fixity.operator.clone(),
                            ValueDefinition {
                                symbol,
                                namespace: Namespace::ValueOperator,
                                defined_in: fixity.defined_in.clone(),
                            },
                        );
                        value_fixities.insert(fixity.operator.clone(), fixity.clone());
                    }
                }
                hir::FixityNamespace::Type => {
                    if let hir::FixityTarget::Type(reference) = fixity.target {
                        types.insert(
                            ScopedName::unqualified(
                                Namespace::TypeOperator,
                                fixity.operator.clone(),
                            ),
                            TypeDefinition {
                                reference,
                                defined_in: fixity.defined_in.clone(),
                            },
                        );
                        type_fixities.insert(fixity.operator.clone(), fixity.clone());
                    }
                }
            }
        }
        Self {
            values,
            types,
            value_fixities,
            type_fixities,
            constructors,
            class_members,
            opaque,
        }
    }
}
