use crate::scope::ScopedName;
use psrs_ast as ast;
use psrs_hir::Namespace;
use psrs_hir::{
    self as hir, Declaration, ExternalKind, ExternalSymbol, ModuleId, SymbolId, TypeId,
};
use psrs_span::TextRange;
use std::collections::{HashMap, HashSet};

mod diagnostics;
mod program;
pub use diagnostics::ResolveWarning;

pub use program::{
    ProgramError, ProgramResolution, ProgramWarning, ResolveOptions, compiler_provided_module,
    resolve_program, resolve_program_partial, resolve_program_partial_with_warnings,
    resolve_program_with_options, resolve_program_with_warnings,
};

mod bootstrap;
mod exports;
mod fixities;
mod instances;
mod interface;
mod module_resolution;
mod names;
mod operators;
mod type_resolution;

pub use bootstrap::bootstrap_externals;
pub(crate) use module_resolution::resolve_ast_module;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolveErrorKind {
    DuplicateDeclaration,
    DuplicateLocalBinding,
    DuplicateExternal,
    DuplicateInstance,
    RedefinedIdentifier,
    UnknownName,
    /// Expression `_` left after section and object-wildcard lowering.
    /// `purs` reports this from `Sugar.Operators.removeBinaryNoParens`.
    IncorrectAnonymousArgument,
    UnknownTypeName,
    DuplicateModule,
    CannotDefinePrimModules,
    ModuleNotFound,
    CycleInModules,
    UnknownImport,
    UnknownImportDataConstructor,
    UnknownExport,
    UnknownExportDataConstructor,
    TransitiveExportError,
    TransitiveDctorExportError,
    ExportConflict,
    /// Two class declarations share one name, the official
    /// `DuplicateTypeClass` error. Every other same-name type-declaration
    /// collision stays a `DeclConflict`.
    DuplicateTypeClass,
    ScopeConflict,
    DeclConflict,
    InvalidHir,
}

impl ResolveErrorKind {
    /// The official PureScript `errorCode` this diagnostic reports, when one
    /// exists. Internal invariants have no compatible code.
    pub fn error_code(self) -> Option<&'static str> {
        Some(match self {
            Self::DuplicateDeclaration => "DuplicateValueDeclaration",
            Self::DuplicateLocalBinding => "OverlappingNamesInLet",
            Self::UnknownName | Self::UnknownTypeName => "UnknownName",
            Self::IncorrectAnonymousArgument => "IncorrectAnonymousArgument",
            Self::DuplicateModule => "DuplicateModule",
            Self::DuplicateTypeClass => "DuplicateTypeClass",
            Self::CannotDefinePrimModules => "CannotDefinePrimModules",
            Self::ModuleNotFound => "ModuleNotFound",
            Self::CycleInModules => "CycleInModules",
            Self::UnknownImport => "UnknownImport",
            Self::UnknownImportDataConstructor => "UnknownImportDataConstructor",
            Self::UnknownExport => "UnknownExport",
            Self::UnknownExportDataConstructor => "UnknownExportDataConstructor",
            Self::TransitiveExportError => "TransitiveExportError",
            Self::TransitiveDctorExportError => "TransitiveDctorExportError",
            Self::ExportConflict => "ExportConflict",
            Self::ScopeConflict => "ScopeConflict",
            Self::DeclConflict => "DeclConflict",
            Self::DuplicateExternal | Self::InvalidHir => return None,
            Self::DuplicateInstance => "DuplicateInstance",
            Self::RedefinedIdentifier => "RedefinedIdent",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolveError {
    pub kind: ResolveErrorKind,
    pub span: TextRange,
    message: String,
}

impl ResolveError {
    fn named(kind: ResolveErrorKind, name: String, span: TextRange) -> Self {
        let message = match kind {
            ResolveErrorKind::DuplicateDeclaration => {
                format!("duplicate declaration `{name}`")
            }
            ResolveErrorKind::DuplicateLocalBinding => {
                format!("duplicate local binding `{name}`")
            }
            ResolveErrorKind::DuplicateExternal => {
                format!("duplicate external symbol `{name}`")
            }
            ResolveErrorKind::DuplicateInstance => {
                format!("duplicate instance name `{name}`")
            }
            ResolveErrorKind::RedefinedIdentifier => {
                format!("the value `{name}` has been defined multiple times")
            }
            ResolveErrorKind::DuplicateModule => format!("duplicate module `{name}`"),
            ResolveErrorKind::DuplicateTypeClass => {
                format!("the type class `{name}` has already been declared")
            }
            ResolveErrorKind::CannotDefinePrimModules => {
                format!("module `{name}` is in the reserved Prim namespace")
            }
            ResolveErrorKind::ModuleNotFound => format!("module `{name}` was not found"),
            ResolveErrorKind::CycleInModules => {
                format!("a module cycle was detected involving `{name}`")
            }
            ResolveErrorKind::UnknownImport => {
                format!("`{name}` is not exported by the imported module")
            }
            ResolveErrorKind::UnknownImportDataConstructor => {
                format!("`{name}` is not a data constructor of the imported type")
            }
            ResolveErrorKind::UnknownExport => {
                format!("`{name}` is not declared in this module")
            }
            ResolveErrorKind::UnknownExportDataConstructor => {
                format!("`{name}` is not a data constructor of the exported type")
            }
            ResolveErrorKind::TransitiveExportError => {
                format!("the export of `{name}` requires another name to be exported")
            }
            ResolveErrorKind::TransitiveDctorExportError => {
                format!("the export of `{name}` requires all of its data constructors")
            }
            ResolveErrorKind::ExportConflict => {
                format!("`{name}` is exported from more than one module")
            }
            ResolveErrorKind::ScopeConflict => {
                format!("`{name}` is in scope from more than one import")
            }
            ResolveErrorKind::DeclConflict => {
                format!("the name `{name}` is declared in more than one type declaration")
            }
            ResolveErrorKind::UnknownName => format!("unknown name `{name}`"),
            ResolveErrorKind::IncorrectAnonymousArgument => {
                "an anonymous function argument appears in an invalid context".to_string()
            }
            ResolveErrorKind::UnknownTypeName => format!("unknown type name `{name}`"),
            ResolveErrorKind::InvalidHir => format!("invalid resolved HIR: {name}"),
        };
        Self {
            kind,
            span,
            message,
        }
    }

    fn invalid_hir(span: TextRange, detail: &str) -> Self {
        Self {
            kind: ResolveErrorKind::InvalidHir,
            span,
            message: format!("resolved HIR invariant failed: {detail}"),
        }
    }

    fn resolution_failure(span: TextRange, detail: &str) -> Self {
        Self {
            kind: ResolveErrorKind::InvalidHir,
            span,
            message: format!("name resolution failed without a diagnostic: {detail}"),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    /// The official PureScript `errorCode` for this diagnostic, if any.
    pub fn error_code(&self) -> Option<&'static str> {
        self.kind.error_code()
    }
}

/// The environment a module resolves against, assembled by the program loader.
#[derive(Clone, Debug, Default)]
pub(crate) struct ModuleInputs {
    pub externals: Vec<ExternalSymbol>,
    pub imports: Vec<hir::Import>,
    pub export_items: Option<ast::ExportList>,
}

/// Resolves local and same-module value names in the currently supported AST.
/// Module IDs are assigned by the caller so a future module loader can own them.
pub fn resolve_module(
    module: ast::Module,
    module_id: ModuleId,
) -> Result<hir::Module, Vec<ResolveError>> {
    resolve_module_with_externals(module, module_id, &[])
}

/// Resolves a single module using an explicit set of known external values.
/// Imports are not resolved here; use [`resolve_program`] for a module graph.
pub fn resolve_module_with_externals(
    module: ast::Module,
    module_id: ModuleId,
    externals: &[ExternalSymbol],
) -> Result<hir::Module, Vec<ResolveError>> {
    resolve_ast_module(
        module,
        module_id,
        ModuleInputs {
            externals: externals.to_vec(),
            imports: Vec::new(),
            export_items: None,
        },
    )
    .into_result()
}

/// The allocated IDs for one type declaration, aligned with its constructors
/// and members.
struct PlannedType {
    id: TypeId,
    constructors: Vec<SymbolId>,
    members: Vec<SymbolId>,
}

/// Allocates IDs and symbols for a module's type declarations and reports
/// conflicts within the type and constructor namespaces (`DeclConflict`). A
/// class name conflicts with either namespace. Constructors are checked first,
/// then the type name, matching the declaration-checking order in `purs`.
fn plan_type_declarations(
    module_id: ModuleId,
    declarations: &[ast::TypeDeclaration],
    first_symbol: u32,
    globals: &mut HashMap<String, SymbolId>,
    errors: &mut Vec<ResolveError>,
) -> (
    Vec<PlannedType>,
    HashMap<ScopedName, TypeId>,
    HashSet<TypeId>,
    u32,
) {
    let mut plans = Vec::with_capacity(declarations.len());
    let mut type_names = HashMap::new();
    let mut opaque_types = HashSet::new();
    let mut constructor_held_names: HashSet<String> = HashSet::new();
    // Type names already held by a class declaration, so a collision is
    // classified: two classes sharing one name are the official
    // `DuplicateTypeClass`, and any other pair stays a `DeclConflict`.
    let mut class_held_names: HashSet<String> = HashSet::new();
    let mut next_symbol = first_symbol;

    for (index, declaration) in declarations.iter().enumerate() {
        let id = TypeId::new(module_id, symbol_index(index));
        let name = declaration.name();

        let mut constructor_symbols = Vec::new();
        let mut constructor_names = HashSet::new();
        for constructor in type_constructors(declaration) {
            if !constructor_names.insert(constructor.name.text.clone())
                || constructor_held_names.contains(&constructor.name.text)
                || class_held_names.contains(&constructor.name.text)
            {
                errors.push(ResolveError::named(
                    ResolveErrorKind::DeclConflict,
                    constructor.name.text.clone(),
                    constructor.name.span,
                ));
            }
            let symbol = SymbolId::new(module_id, next_symbol);
            next_symbol += 1;
            constructor_symbols.push(symbol);
            globals
                .entry(constructor.name.text.clone())
                .or_insert(symbol);
        }

        if type_names.contains_key(&ScopedName::unqualified(Namespace::Type, name.text.clone()))
            || type_names.contains_key(&ScopedName::unqualified(
                Namespace::Class,
                name.text.clone(),
            ))
            || (matches!(declaration, ast::TypeDeclaration::Class(_))
                && constructor_held_names.contains(&name.text))
        {
            let kind = if matches!(declaration, ast::TypeDeclaration::Class(_))
                && class_held_names.contains(&name.text)
            {
                ResolveErrorKind::DuplicateTypeClass
            } else {
                ResolveErrorKind::DeclConflict
            };
            errors.push(ResolveError::named(kind, name.text.clone(), name.span));
        }
        if matches!(declaration, ast::TypeDeclaration::Class(_)) {
            class_held_names.insert(name.text.clone());
        }
        if matches!(declaration, ast::TypeDeclaration::Foreign(_)) {
            opaque_types.insert(id);
        }
        for constructor in type_constructors(declaration) {
            constructor_held_names.insert(constructor.name.text.clone());
        }
        let namespace = if matches!(declaration, ast::TypeDeclaration::Class(_)) {
            Namespace::Class
        } else {
            Namespace::Type
        };
        type_names.insert(ScopedName::unqualified(namespace, name.text.clone()), id);

        let mut member_symbols = Vec::new();
        for member in type_members(declaration) {
            let symbol = SymbolId::new(module_id, next_symbol);
            next_symbol += 1;
            member_symbols.push(symbol);
            globals.entry(member.name.text.clone()).or_insert(symbol);
        }

        plans.push(PlannedType {
            id,
            constructors: constructor_symbols,
            members: member_symbols,
        });
    }

    (plans, type_names, opaque_types, next_symbol)
}

fn type_constructors(declaration: &ast::TypeDeclaration) -> Vec<&ast::DataConstructor> {
    match declaration {
        ast::TypeDeclaration::Data(declaration) => declaration.constructors.iter().collect(),
        ast::TypeDeclaration::Newtype(declaration) => declaration.constructor.iter().collect(),
        _ => Vec::new(),
    }
}

fn type_members(declaration: &ast::TypeDeclaration) -> &[ast::ClassMember] {
    match declaration {
        ast::TypeDeclaration::Class(declaration) => &declaration.members,
        _ => &[],
    }
}

fn symbol_index(index: usize) -> u32 {
    u32::try_from(index).expect("a source module cannot contain more declarations than its range")
}

/// Allocates a symbol for a `foreign import` in the reserved intrinsic module,
/// offset by the declaring module so modules cannot collide.
fn foreign_symbol(module_id: ModuleId, index: usize) -> SymbolId {
    let index = psrs_hir::FOREIGN_SYMBOL_BASE
        .wrapping_add(module_id.0.wrapping_mul(0x1_0000))
        .wrapping_add(index as u32);
    SymbolId::new(ModuleId::INTRINSICS, index)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod namespace_tests;
