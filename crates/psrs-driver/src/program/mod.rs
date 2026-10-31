//! Multi-module program pipelines: resolution, dependency-ordered type
//! checking against imported signatures, Core lowering, and linking.

use super::{
    DiagnosticOrigin, ProgramDiagnostic, ProgramWarning, Warning, coded_diagnostic, diagnostic,
    lower_source_to_ast,
};

pub use compilation::compile_program_sources;
pub use lenient::{
    check_program_kinds_lenient, check_program_kinds_lenient_with_warnings, check_program_lenient,
    check_program_lenient_with_warnings, check_program_types_lenient,
    check_program_types_lenient_with_warnings,
};
#[cfg(test)]
pub(crate) use library::compile_program_sources_with_prelude_target;
pub use library::{
    check_program_kinds_lenient_with_prelude, check_program_lenient_with_prelude,
    check_program_types_lenient_with_prelude, compile_program_sources_with_complete_support,
    compile_program_sources_with_prelude, compile_program_sources_with_prelude_diagnosis,
    compile_program_sources_with_prelude_report,
};
use std::collections::{HashMap, HashSet};

mod compilation;
mod effects;
mod graph;
mod lenient;
mod library;
mod lowering;
mod reports;
mod signatures;
mod support;
use support::SupportEnvironment;

pub(crate) use reports::typecheck_warnings;
pub use reports::{
    check_program, check_program_with_warnings, typecheck_program_sources,
    typecheck_program_sources_with_warnings,
};

fn desugar_diagnostic(error: psrs_desugar::DesugarError) -> super::Diagnostic {
    let kind = (error.message == "boolean literal pattern survived P4 desugaring")
        .then_some(psrs_backend::BackendErrorKind::UnsupportedSource);
    super::Diagnostic {
        stage: "P4 desugar",
        span: error.span,
        message: error.message.into(),
        code: None,
        kind,
    }
}

use graph::{imported_instance_declarations, module_dependencies, module_table, typecheck_order};

#[cfg(test)]
pub(crate) fn lower_program_to_core(
    sources: &[(&str, &str)],
) -> Result<psrs_core::Module, Vec<ProgramDiagnostic>> {
    lower_program_to_core_with_trusted_prefix(sources, 0)
}

#[cfg(test)]
pub(crate) fn lower_program_to_core_with_trusted_prefix(
    sources: &[(&str, &str)],
    trusted_prefix: usize,
) -> Result<psrs_core::Module, Vec<ProgramDiagnostic>> {
    lower_program_to_core_with_trusted_prefix_and_warnings(sources, trusted_prefix)
        .map(|(core, _warnings)| core)
}

#[cfg(test)]
pub(crate) fn lower_program_to_core_with_trusted_prefix_and_warnings(
    sources: &[(&str, &str)],
    trusted_prefix: usize,
) -> Result<(psrs_core::Module, Vec<ProgramWarning>), Vec<ProgramDiagnostic>> {
    lower_program_to_core_and_warnings(sources, trusted_prefix)
}

pub(super) use lowering::lower_program_to_core_and_warnings;

/// Resolves a program from a list of `(source_name, source_text)` pairs. Module
/// IDs equal each source's index in the list. This is the module-graph entry
/// point used to measure module, import, export, and name resolution.
pub fn resolve_program_sources(
    sources: &[(&str, &str)],
) -> Result<Vec<psrs_hir::Module>, Vec<ProgramDiagnostic>> {
    resolve_program_sources_with_warnings(sources).map(|(modules, _warnings)| modules)
}

pub fn resolve_program_sources_with_warnings(
    sources: &[(&str, &str)],
) -> Result<(Vec<psrs_hir::Module>, Vec<ProgramWarning>), Vec<ProgramDiagnostic>> {
    let mut modules = Vec::with_capacity(sources.len());
    let mut errors = Vec::new();
    for (index, (name, text)) in sources.iter().enumerate() {
        match lower_source_to_ast(name, text) {
            Ok(module) => modules.push(module),
            Err(diagnostics) => {
                for diagnostic in diagnostics {
                    errors.push(ProgramDiagnostic {
                        source: DiagnosticOrigin::Source(index),
                        diagnostic,
                    });
                }
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    match psrs_resolve::resolve_program_with_warnings(
        modules,
        psrs_resolve::ResolveOptions::default(),
    ) {
        Ok((resolved, warnings)) => Ok((resolved, resolution_warnings(warnings))),
        Err(program_errors) => Err(program_errors
            .into_iter()
            .map(|error| ProgramDiagnostic {
                source: DiagnosticOrigin::Source(error.module),
                diagnostic: coded_diagnostic(
                    "P3 resolve",
                    error.error.span,
                    error.error.error_code(),
                    error.error.message(),
                ),
            })
            .collect()),
    }
}

fn resolution_warnings(warnings: Vec<psrs_resolve::ProgramWarning>) -> Vec<ProgramWarning> {
    warnings
        .into_iter()
        .map(|warning| ProgramWarning {
            source: DiagnosticOrigin::Source(warning.module),
            diagnostic: coded_diagnostic(
                "P3 resolve",
                warning.warning.span,
                Some(warning.warning.error_code()),
                warning.warning.message(),
            ),
        })
        .collect()
}

pub(crate) fn check_program_with_trusted_prefix_and_warnings(
    sources: &[(&str, &str)],
    trusted_prefix: usize,
) -> Result<Vec<ProgramWarning>, Vec<ProgramDiagnostic>> {
    typecheck_program_sources_with_trusted_prefix_and_warnings(sources, trusted_prefix)
        .map(|(_modules, warnings)| warnings)
}

fn typecheck_program_sources_with_trusted_prefix_and_warnings(
    sources: &[(&str, &str)],
    trusted_prefix: usize,
) -> Result<(Vec<psrs_thir::Module>, Vec<ProgramWarning>), Vec<ProgramDiagnostic>> {
    let (modules, mut warnings) = resolve_program_sources_with_warnings(sources)?;
    let (typed, type_warnings) = typecheck_program_with_warnings(modules, trusted_prefix)?;
    warnings.extend(type_warnings);
    Ok((typed, warnings))
}

pub(super) fn typecheck_program_with_warnings(
    modules: Vec<psrs_hir::Module>,
    _trusted_prefix: usize,
) -> Result<(Vec<psrs_thir::Module>, Vec<ProgramWarning>), Vec<ProgramDiagnostic>> {
    typecheck_resolved_program_with_warnings(modules, SupportEnvironment::Imports)
}

fn typecheck_resolved_program_with_warnings(
    modules: Vec<psrs_hir::Module>,
    support: SupportEnvironment,
) -> Result<(Vec<psrs_thir::Module>, Vec<ProgramWarning>), Vec<ProgramDiagnostic>> {
    let true_symbols = psrs_desugar::true_symbols(&modules);
    let mut desugared = Vec::with_capacity(modules.len());
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    for (source, module) in modules.into_iter().enumerate() {
        match psrs_desugar::desugar_module_with_true_symbols(module, &true_symbols) {
            Ok(module) => desugared.push(module),
            Err(module_errors) => {
                for error in module_errors {
                    errors.push(ProgramDiagnostic {
                        source: DiagnosticOrigin::Source(source),
                        diagnostic: desugar_diagnostic(error),
                    });
                }
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let modules = desugared;
    // Kind checking runs once for the whole program and produces the one
    // environment every module's type check consumes. Its diagnostics are
    // reported here rather than dropped: a conflict in module A is reported
    // against A's declaration even though B's use exposed it.
    let (checked_kinds, kind_diagnostics) = psrs_kind::check_program(&modules);
    let failed_kind_modules = kind_failure_modules(&kind_diagnostics);
    for error in kind_diagnostics {
        errors.push(ProgramDiagnostic {
            // A diagnostic about a compiler-provided declaration names no source
            // module, so it belongs to the program rather than to an index in
            // the caller's source list.
            source: if error.origin == psrs_hir::ModuleId::INTRINSICS {
                DiagnosticOrigin::Program
            } else {
                DiagnosticOrigin::Source(error.origin.0 as usize)
            },
            diagnostic: coded_diagnostic(
                "P5 kind check",
                error.span,
                Some(error.code),
                error.message,
            ),
        });
    }
    let mut known_types = modules
        .iter()
        .flat_map(|module| module.types.iter().cloned())
        .collect::<Vec<_>>();
    known_types.extend(
        psrs_hir::primitive_type_declarations()
            .into_iter()
            .map(|(_, declaration)| declaration),
    );
    // Value declarations are program-wide so a deriving rule can pin a core
    // library value to its declaring identity.
    let known_values = modules
        .iter()
        .flat_map(|module| module.declarations.iter().cloned())
        .collect::<Vec<_>>();
    // Instance declarations are threaded per module, like values: a module can
    // only select an instance declared in a module it imports, directly or
    // transitively.
    let instance_sets = modules
        .iter()
        .map(|module| module.instances.clone())
        .collect::<Vec<_>>();
    let exported_instances = modules
        .iter()
        .map(|module| {
            module.exports.as_ref().map(|exports| {
                exports
                    .instances
                    .iter()
                    .map(|instance| instance.symbol)
                    .collect()
            })
        })
        .collect::<Vec<_>>();
    let mut dependencies = module_dependencies(&modules);
    support.dependencies(&mut dependencies)?;
    // A re-exported symbol is declared in the module that owns it, so the
    // signature table is global: a module that imports an exported symbol finds
    // its declared type even when it imported it through an umbrella module.
    // Foreign imports contribute the same way; their type lives on the
    // external rather than on a value declaration.
    let signatures = signatures::declared_signatures(&modules);
    let order = typecheck_order(&dependencies);
    let module_names = modules
        .iter()
        .map(|module| (module.id, module.name.clone()))
        .collect::<HashMap<_, _>>();
    let mut slots = modules.into_iter().map(Some).collect::<Vec<_>>();
    let mut typed = (0..slots.len()).map(|_| None).collect::<Vec<_>>();
    let mut value_interfaces = HashMap::new();
    let mut instance_interfaces = HashMap::new();
    let mut checked_modules = HashSet::new();
    let mut checked_definitions = HashMap::new();
    for index in order {
        let Some(module) = slots[index].take() else {
            continue;
        };
        if failed_kind_modules.contains(&module.id) {
            continue;
        }
        if !graph::dependencies_checked(&dependencies[index], &checked_modules) {
            if errors.is_empty() {
                errors.push(ProgramDiagnostic {
                    source: DiagnosticOrigin::Source(index),
                    diagnostic: diagnostic(
                        "P5 typecheck",
                        module.span,
                        "module dependency has no successful checked interface".to_owned(),
                    ),
                });
            }
            continue;
        }
        let imported = signatures::imported_signatures(&module, &signatures);
        let mut checked_values = signatures::imported_signatures(&module, &value_interfaces);
        support.values(module.id, &value_interfaces, &mut checked_values);
        let imported_instances = imported_instance_declarations(
            &dependencies,
            index,
            &instance_sets,
            &exported_instances,
        );
        let checked_instances = imported_instances
            .iter()
            .filter_map(|instance| {
                instance_interfaces.get(&instance.symbol).map(
                    |signature: &psrs_typecheck::CheckedInstanceSignature| {
                        (instance.symbol, signature.clone())
                    },
                )
            })
            .collect::<HashMap<_, _>>();
        let check =
            psrs_typecheck::typecheck_module_with_checked_kinds_and_module_names_and_warnings(
                module,
                &imported,
                None,
                false,
                psrs_typecheck::TypecheckContext {
                    checked_definitions: &checked_definitions,
                    known_types: &known_types,
                    known_values: &known_values,
                    imported_instances: &imported_instances,
                    module_names: &module_names,
                    checked_kinds: &checked_kinds,
                    checked_values: &checked_values,
                    checked_instances: &checked_instances,
                },
            );
        match check {
            Ok(output) => {
                value_interfaces.extend(output.values);
                instance_interfaces.extend(output.instances);
                checked_modules.insert(index);
                let module = std::sync::Arc::new(output.module);
                checked_definitions.insert(module.id, module.clone());
                typed[index] = Some(module);
                warnings.extend(output.warnings.into_iter().map(|warning| ProgramWarning {
                    source: DiagnosticOrigin::Source(index),
                    diagnostic: coded_diagnostic(
                        "P5 typecheck",
                        warning.span,
                        Some(warning.error_code()),
                        warning.message,
                    ),
                }));
            }
            Err(module_errors) => {
                for error in module_errors {
                    errors.push(ProgramDiagnostic {
                        source: DiagnosticOrigin::Source(index),
                        diagnostic: coded_diagnostic(
                            "P5 typecheck",
                            error.span,
                            error.error_code(),
                            error.message(),
                        ),
                    });
                }
            }
        }
    }
    if errors.is_empty() {
        drop(checked_definitions);
        Ok((
            typed
                .into_iter()
                .flatten()
                .map(std::sync::Arc::unwrap_or_clone)
                .collect(),
            warnings,
        ))
    } else {
        Err(errors)
    }
}

/// The modules a program-level kind check reported a diagnostic against.
///
/// A module whose kind failed is not type checked: term inference consumes the
/// checked kind environment, so an errored module would otherwise be elaborated
/// against a kind that no module ever checked. The set is keyed by the module
/// that *declares* the offending type, which is how a cross-module conflict
/// stops the declaration rather than the use that exposed it.
fn kind_failure_modules(diagnostics: &[psrs_kind::KindDiagnostic]) -> HashSet<psrs_hir::ModuleId> {
    diagnostics.iter().map(|error| error.origin).collect()
}
