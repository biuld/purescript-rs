use super::{
    ModuleInputs, ResolveError, ResolveErrorKind, bootstrap_externals, resolve_ast_module,
};
use psrs_ast as ast;
use psrs_hir::{self as hir, ImportedSymbol, ImportedType, ModuleId, SymbolId, TypeReference};
use psrs_span::TextRange;
use std::collections::{HashMap, HashSet};

#[cfg(test)]
mod prim_and_negate_tests;
#[cfg(test)]
mod primitive_interface_tests;
#[cfg(test)]
mod tests;

use super::interface::Interface;
use crate::scope::ScopedName;
use psrs_hir::Namespace;
mod imports;
use imports::build_import;

/// Whether the compiler provides `name` as a primitive interface rather than
/// from source. A library file with the same name must not shadow it.
pub fn compiler_provided_module(name: &str) -> bool {
    Interface::primitive_module(name).is_some()
}

/// A resolution error tied to one module of a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramError {
    pub module: usize,
    pub error: ResolveError,
}

/// A P3 warning attributed to its introducing source module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramWarning {
    pub module: usize,
    pub warning: super::ResolveWarning,
}

/// All P3 outcomes, including warnings from modules that subsequently fail.
pub struct ProgramResolution {
    pub modules: Vec<Option<hir::Module>>,
    pub errors: Vec<ProgramError>,
    pub warnings: Vec<ProgramWarning>,
}

/// Options that control how strictly a program is resolved.
#[derive(Clone, Copy, Debug, Default)]
pub struct ResolveOptions {
    /// Continue resolving modules whose imports cannot be found, treating a
    /// missing import as introducing no names. This collects every diagnostic a
    /// module can produce instead of stopping at the first missing import and is
    /// used to measure resolution coverage against the corpus.
    pub tolerate_missing_modules: bool,
}

/// Resolves a whole program: assigns module IDs, builds the import graph, and
/// resolves each module against the interfaces of its dependencies. Modules are
/// returned in input order with IDs equal to their input index.
pub fn resolve_program(modules: Vec<ast::Module>) -> Result<Vec<hir::Module>, Vec<ProgramError>> {
    resolve_program_with_options(modules, ResolveOptions::default())
}

/// Resolves a whole program with explicit [`ResolveOptions`].
pub fn resolve_program_with_options(
    modules: Vec<ast::Module>,
    options: ResolveOptions,
) -> Result<Vec<hir::Module>, Vec<ProgramError>> {
    let (resolved, errors) = resolve_program_partial(modules, options);
    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(resolved
        .into_iter()
        .map(|module| module.expect("every module in the order was resolved"))
        .collect())
}

/// Resolves as much of a program as possible. Every module that resolves
/// successfully is returned in input order; modules that fail are `None`.
/// Diagnostics for all failures, including tolerated missing modules, are
/// returned so a caller can report them or continue with the resolved subset.
pub fn resolve_program_partial(
    modules: Vec<ast::Module>,
    options: ResolveOptions,
) -> (Vec<Option<hir::Module>>, Vec<ProgramError>) {
    let output = resolve_program_partial_with_warnings(modules, options);
    (output.modules, output.errors)
}

pub fn resolve_program_with_warnings(
    modules: Vec<ast::Module>,
    options: ResolveOptions,
) -> Result<(Vec<hir::Module>, Vec<ProgramWarning>), Vec<ProgramError>> {
    let output = resolve_program_partial_with_warnings(modules, options);
    if !output.errors.is_empty() {
        return Err(output.errors);
    }
    Ok((
        output
            .modules
            .into_iter()
            .map(|module| module.expect("all modules resolved"))
            .collect(),
        output.warnings,
    ))
}

pub fn resolve_program_partial_with_warnings(
    modules: Vec<ast::Module>,
    options: ResolveOptions,
) -> ProgramResolution {
    let names: Vec<String> = modules
        .iter()
        .map(|module| module.name.text.clone())
        .collect();
    let mut errors = Vec::new();

    let mut registry: HashMap<String, usize> = HashMap::new();
    for (index, module) in modules.iter().enumerate() {
        if registry.insert(module.name.text.clone(), index).is_some() {
            errors.push(ProgramError {
                module: index,
                error: ResolveError::named(
                    ResolveErrorKind::DuplicateModule,
                    module.name.text.clone(),
                    module.name.span,
                ),
            });
        }
    }
    if !errors.is_empty() {
        return ProgramResolution {
            modules: (0..modules.len()).map(|_| None).collect(),
            errors,
            warnings: vec![],
        };
    }

    let edges = build_edges(&modules, &registry, &mut errors);
    if !options.tolerate_missing_modules && !errors.is_empty() {
        return ProgramResolution {
            modules: (0..modules.len()).map(|_| None).collect(),
            errors,
            warnings: vec![],
        };
    }

    let order = topological_order(&edges, &names, &mut errors);
    if !options.tolerate_missing_modules && !errors.is_empty() {
        return ProgramResolution {
            modules: (0..modules.len()).map(|_| None).collect(),
            errors,
            warnings: vec![],
        };
    }

    let mut ast_modules: Vec<Option<ast::Module>> = modules.into_iter().map(Some).collect();
    let mut interfaces: Vec<Option<Interface>> = (0..ast_modules.len()).map(|_| None).collect();
    let mut resolved: Vec<Option<hir::Module>> = (0..ast_modules.len()).map(|_| None).collect();

    let mut warnings = Vec::new();
    for &index in &order {
        let Some(module) = ast_modules[index].take() else {
            continue;
        };
        let imports = build_imports(index, &module, &registry, &interfaces, &mut errors);
        let inputs = ModuleInputs {
            externals: bootstrap_externals(),
            imports,
            export_items: module.exports.clone(),
        };
        let output = resolve_ast_module(module, ModuleId(index as u32), inputs);
        warnings.extend(output.warnings.into_iter().map(|warning| ProgramWarning {
            module: index,
            warning,
        }));
        errors.extend(output.errors.into_iter().map(|error| ProgramError {
            module: index,
            error,
        }));
        if let Some(module) = output.module {
            interfaces[index] = Some(Interface::from_module(&module));
            resolved[index] = Some(module);
        }
    }

    ProgramResolution {
        modules: resolved,
        errors,
        warnings,
    }
}

fn build_edges(
    modules: &[ast::Module],
    registry: &HashMap<String, usize>,
    errors: &mut Vec<ProgramError>,
) -> Vec<Vec<(usize, TextRange)>> {
    let mut edges = Vec::with_capacity(modules.len());
    for (index, module) in modules.iter().enumerate() {
        let mut module_edges = Vec::new();
        for import in &module.imports {
            match registry.get(&import.module.text) {
                Some(target) => module_edges.push((*target, import.span)),
                None if Interface::primitive_module(&import.module.text).is_some() => {}
                None => errors.push(ProgramError {
                    module: index,
                    error: ResolveError::named(
                        ResolveErrorKind::ModuleNotFound,
                        import.module.text.clone(),
                        import.module.span,
                    ),
                }),
            }
        }
        edges.push(module_edges);
    }
    edges
}

fn topological_order(
    edges: &[Vec<(usize, TextRange)>],
    names: &[String],
    errors: &mut Vec<ProgramError>,
) -> Vec<usize> {
    let mut state = vec![State::Unvisited; edges.len()];
    let mut order = Vec::with_capacity(edges.len());
    for index in 0..edges.len() {
        visit(index, edges, names, &mut state, &mut order, errors);
    }
    order
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Unvisited,
    Visiting,
    Done,
}

fn visit(
    index: usize,
    edges: &[Vec<(usize, TextRange)>],
    names: &[String],
    state: &mut [State],
    order: &mut Vec<usize>,
    errors: &mut Vec<ProgramError>,
) {
    match state[index] {
        State::Done => return,
        State::Visiting => return,
        State::Unvisited => {}
    }
    state[index] = State::Visiting;
    for (target, span) in &edges[index] {
        if state[*target] == State::Visiting {
            errors.push(ProgramError {
                module: index,
                error: ResolveError::named(
                    ResolveErrorKind::CycleInModules,
                    names[*target].clone(),
                    *span,
                ),
            });
        } else {
            visit(*target, edges, names, state, order, errors);
        }
    }
    state[index] = State::Done;
    order.push(index);
}

fn build_imports(
    module_index: usize,
    module: &ast::Module,
    registry: &HashMap<String, usize>,
    interfaces: &[Option<Interface>],
    errors: &mut Vec<ProgramError>,
) -> Vec<hir::Import> {
    let mut imports = Vec::with_capacity(module.imports.len());
    for import in &module.imports {
        let (target, interface) = match registry.get(&import.module.text).copied() {
            Some(target) => (ModuleId(target as u32), interfaces[target].clone()),
            None => {
                let Some(interface) = Interface::primitive_module(&import.module.text) else {
                    continue;
                };
                (ModuleId::COMPILER_PRELUDE, Some(interface))
            }
        };
        imports.push(build_import(
            module_index,
            import,
            target,
            interface.as_ref(),
            errors,
        ));
    }
    imports
}

fn unknown_import(module_index: usize, name: &ast::Name, errors: &mut Vec<ProgramError>) {
    errors.push(ProgramError {
        module: module_index,
        error: ResolveError::named(
            ResolveErrorKind::UnknownImport,
            name.text.clone(),
            name.span,
        ),
    });
}

fn imported(
    definition: &super::interface::ValueDefinition,
    local_name: &str,
    external_name: &str,
    span: TextRange,
) -> ImportedSymbol {
    ImportedSymbol {
        symbol: definition.symbol,
        namespace: definition.namespace,
        defined_in: definition.defined_in.clone(),
        local_name: local_name.to_string(),
        external_name: external_name.to_string(),
        span,
    }
}

fn imported_type(
    definition: &super::interface::TypeDefinition,
    key: &ScopedName,
    span: TextRange,
    interface: &Interface,
) -> ImportedType {
    ImportedType {
        defined_in: definition.defined_in.clone(),
        reference: definition.reference,
        name: key.name.clone(),
        span,
        opaque: reference_is_opaque(interface, definition.reference),
        namespace: key.namespace,
        constructors: Vec::new(),
    }
}

fn reference_is_opaque(interface: &Interface, reference: TypeReference) -> bool {
    match reference {
        TypeReference::Builtin(_) => false,
        TypeReference::Named(id) => interface.opaque.contains(&id),
    }
}
