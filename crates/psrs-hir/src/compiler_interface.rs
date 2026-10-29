//! Canonical compiler/library interface bindings, owned at name resolution.
//! This registry declares identities, not typechecker or runtime behavior.
//! Source implementations keep their declarations and ordinary module TypeIds.
use super::{CompilerClass, Intrinsic, Namespace, TypeId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterfaceImplementation {
    Compiler,
    Source,
}

pub struct CompilerInterface {
    pub module: &'static str,
    pub implementation: InterfaceImplementation,
    pub values: &'static [(&'static str, Intrinsic)],
    pub types: &'static [CompilerType],
    pub classes: &'static [(&'static str, CompilerClass)],
}

/// A named export's namespace and original declaration owner are interface
/// facts. A compiler-provided facade can expose a class declared elsewhere.
pub struct CompilerType {
    pub name: &'static str,
    pub namespace: Namespace,
    pub id: TypeId,
    pub defined_in: &'static str,
}

pub const COMPILER_INTERFACES: &[CompilerInterface] = &[
    CompilerInterface {
        module: "Safe.Coerce",
        implementation: InterfaceImplementation::Compiler,
        values: &[("coerce", Intrinsic::Coerce)],
        types: &[CompilerType {
            name: "Coercible",
            namespace: Namespace::Class,
            id: TypeId::COERCIBLE,
            defined_in: "Prim.Coerce",
        }],
        classes: &[],
    },
    CompilerInterface {
        module: "Unsafe.Coerce",
        implementation: InterfaceImplementation::Compiler,
        values: &[("unsafeCoerce", Intrinsic::UnsafeCoerce)],
        types: &[],
        classes: &[],
    },
    CompilerInterface {
        module: "Data.Reflectable",
        implementation: InterfaceImplementation::Source,
        values: &[],
        types: &[],
        classes: &[("Reflectable", CompilerClass::Reflectable)],
    },
    CompilerInterface {
        module: "Data.Symbol",
        implementation: InterfaceImplementation::Source,
        values: &[],
        types: &[],
        classes: &[("IsSymbol", CompilerClass::IsSymbol)],
    },
    // The effect-agnostic delimited-control surface. The carrier and the control
    // primitives are compiler-owned; no pass recognizes a concrete operation.
    CompilerInterface {
        module: "Prim.Control",
        implementation: InterfaceImplementation::Compiler,
        values: &[
            ("return", Intrinsic::ControlReturn),
            ("bind", Intrinsic::ControlBind),
            ("perform", Intrinsic::ControlPerform),
            ("run", Intrinsic::ControlRun),
            ("handle", Intrinsic::ControlHandle),
            ("once", Intrinsic::ControlOnce),
            ("resume", Intrinsic::ControlResume),
            ("cancel", Intrinsic::ControlCancel),
        ],
        types: &[
            CompilerType {
                name: "Control",
                namespace: Namespace::Type,
                id: TypeId::CONTROL,
                defined_in: "Prim.Control",
            },
            CompilerType {
                name: "Resumption",
                namespace: Namespace::Type,
                id: TypeId::RESUMPTION,
                defined_in: "Prim.Control",
            },
        ],
        classes: &[],
    },
];

pub fn compiler_interface(module: &str) -> Option<&'static CompilerInterface> {
    COMPILER_INTERFACES
        .iter()
        .find(|interface| interface.module == module)
}
