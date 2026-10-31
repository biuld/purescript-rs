use super::*;

/// Resolves a program while tolerating imports whose modules are not provided,
/// and reports every resolution diagnostic. This is used to measure module,
/// import, export, and name resolution against the corpus, where support
/// libraries such as `Prelude` are not part of the input.
pub fn check_program_lenient(sources: &[(&str, &str)]) -> Result<(), Vec<ProgramDiagnostic>> {
    resolve_program_lenient(sources).map(|_| ())
}

/// Returns P3 warnings from successful lenient resolution.
pub fn check_program_lenient_with_warnings(
    sources: &[(&str, &str)],
) -> Result<Vec<ProgramWarning>, Vec<ProgramDiagnostic>> {
    resolve_program_lenient(sources).map(|(_, warnings)| warnings)
}

/// Resolves a lenient program and then kind-checks every module that resolved.
/// Missing support libraries still produce resolution diagnostics, but a module
/// that resolves without them is kind-checked, so the M3 layer is measurable
/// against the corpus.
pub fn check_program_kinds_lenient(sources: &[(&str, &str)]) -> Result<(), Vec<ProgramDiagnostic>> {
    check_program_kinds_lenient_with_warnings(sources).map(|_| ())
}

/// Returns P3 warnings while retaining the lenient diagnostic checks.
pub fn check_program_kinds_lenient_with_warnings(
    sources: &[(&str, &str)],
) -> Result<Vec<ProgramWarning>, Vec<ProgramDiagnostic>> {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let resolved = desugar_resolved(
        resolve_partial(sources, &mut errors, &mut warnings),
        &mut errors,
    );
    // One program-level run over the modules that resolved. A module whose
    // import could not be satisfied has no resolved module to depend on, so the
    // run stays closed over the type declarations it can see.
    let (_, diagnostics) = psrs_kind::check_program(&resolved);
    for error in diagnostics {
        errors.push(ProgramDiagnostic {
            source: DiagnosticOrigin::Source(error.origin.0 as usize),
            diagnostic: coded_diagnostic(
                "P5 kind check",
                error.span,
                Some(error.code),
                error.message,
            ),
        });
    }
    if errors.is_empty() {
        Ok(warnings)
    } else {
        Err(errors)
    }
}

/// Resolves a program leniently, then kind-checks and type checks every module
/// that resolved, and reports every diagnostic from every stage.
///
/// This is the M4/M5 measurement entry point. It is lenient in the same way as
/// [`check_program_kinds_lenient`]: a module whose import cannot be satisfied is
/// reported and skipped rather than aborting the program, so a corpus case that
/// needs a library module we do not provide still reaches the type checker for
/// the modules it does provide. A module is type checked only when it
/// desugars and kind checks, so a type error is never attributed to a module
/// that failed an earlier stage.
pub fn check_program_types_lenient(sources: &[(&str, &str)]) -> Result<(), Vec<ProgramDiagnostic>> {
    check_program_types_lenient_with_warnings(sources).map(|_| ())
}

/// Returns P3 warnings while retaining the lenient diagnostic checks.
pub fn check_program_types_lenient_with_warnings(
    sources: &[(&str, &str)],
) -> Result<Vec<ProgramWarning>, Vec<ProgramDiagnostic>> {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let resolved = desugar_resolved(
        resolve_partial(sources, &mut errors, &mut warnings),
        &mut errors,
    );
    let (checked_kinds, kind_diagnostics) = psrs_kind::check_program(&resolved);
    let failed_kind_modules = kind_failure_modules(&kind_diagnostics);
    for error in kind_diagnostics {
        errors.push(ProgramDiagnostic {
            source: DiagnosticOrigin::Source(error.origin.0 as usize),
            diagnostic: coded_diagnostic(
                "P5 kind check",
                error.span,
                Some(error.code),
                error.message,
            ),
        });
    }
    let signatures = super::signatures::declared_signatures(&resolved);
    let mut known_types = resolved
        .iter()
        .flat_map(|module| module.types.iter().cloned())
        .collect::<Vec<_>>();
    known_types.extend(
        psrs_hir::primitive_type_declarations()
            .into_iter()
            .map(|(_, declaration)| declaration),
    );
    let known_values = resolved
        .iter()
        .flat_map(|module| module.declarations.iter().cloned())
        .collect::<Vec<_>>();
    // Every per-module table below is indexed by the module's own `ModuleId`,
    // which is its position in `sources`. `resolved` holds only the sources that
    // reached resolution, so enumerating it would both attribute a diagnostic to
    // whichever module took that slot and answer a dependency lookup with
    // another module's declarations.
    let instance_sets = module_table(&resolved, Vec::new(), |module| module.instances.clone());
    let exported_instances = module_table(&resolved, None, |module| {
        module.exports.as_ref().map(|exports| {
            exports
                .instances
                .iter()
                .map(|instance| instance.symbol)
                .collect()
        })
    });
    let dependencies = module_dependencies(&resolved);
    let module_names = resolved
        .iter()
        .map(|module| (module.id, module.name.clone()))
        .collect::<HashMap<_, _>>();

    let mut value_interfaces = HashMap::new();
    let mut instance_interfaces = HashMap::new();
    let mut checked_definitions = HashMap::new();
    let mut checked = HashSet::new();
    let mut slots = module_table(&resolved, None, |module| Some(module.clone()));
    for source in typecheck_order(&dependencies) {
        let Some(module) = slots.get_mut(source).and_then(Option::take) else {
            continue;
        };
        if failed_kind_modules.contains(&module.id) {
            continue;
        }
        if !graph::dependencies_checked(&dependencies[source], &checked) {
            if errors.is_empty() {
                errors.push(ProgramDiagnostic {
                    source: DiagnosticOrigin::Source(source),
                    diagnostic: diagnostic(
                        "P5 typecheck",
                        module.span,
                        "module dependency has no successful checked interface".to_owned(),
                    ),
                });
            }
            continue;
        }
        let imported = super::signatures::imported_signatures(&module, &signatures);
        let checked_values = super::signatures::imported_signatures(&module, &value_interfaces);
        let imported_instances = imported_instance_declarations(
            &dependencies,
            source,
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
        if let Err(module_errors) = check.as_ref() {
            for error in module_errors {
                errors.push(ProgramDiagnostic {
                    source: DiagnosticOrigin::Source(source),
                    diagnostic: coded_diagnostic(
                        "P5 typecheck",
                        error.span,
                        error.error_code(),
                        error.message(),
                    ),
                });
            }
        }
        if let Ok(output) = check {
            value_interfaces.extend(output.values);
            instance_interfaces.extend(output.instances);
            checked.insert(source);
            checked_definitions.insert(output.module.id, std::sync::Arc::new(output.module));
        }
    }
    if errors.is_empty() {
        Ok(warnings)
    } else {
        Err(errors)
    }
}

fn desugar_resolved(
    resolved: Vec<psrs_hir::Module>,
    errors: &mut Vec<ProgramDiagnostic>,
) -> Vec<psrs_hir::Module> {
    let true_symbols = psrs_desugar::true_symbols(&resolved);
    let mut desugared = Vec::with_capacity(resolved.len());
    for module in resolved {
        let source = module.id.0 as usize;
        match psrs_desugar::desugar_module_with_true_symbols(module, &true_symbols) {
            Ok(module) => desugared.push(module),
            Err(module_errors) => {
                for error in module_errors {
                    errors.push(ProgramDiagnostic {
                        source: DiagnosticOrigin::Source(source),
                        diagnostic: super::desugar_diagnostic(error),
                    });
                }
            }
        }
    }
    desugared
}

/// Resolves leniently, pushing every resolution and parse diagnostic into
/// `errors` and returning the modules that resolved, in source order. A source
/// that does not parse or cannot resolve has no entry, which is what keeps later
/// stages from attributing an error to it.
fn resolve_partial(
    sources: &[(&str, &str)],
    errors: &mut Vec<ProgramDiagnostic>,
    warnings: &mut Vec<ProgramWarning>,
) -> Vec<psrs_hir::Module> {
    let mut modules = match lower_program_to_ast(sources) {
        Ok(modules) => modules,
        Err(parse_errors) => {
            errors.extend(parse_errors);
            return Vec::new();
        }
    };
    let options = psrs_resolve::ResolveOptions {
        tolerate_missing_modules: true,
    };
    let output =
        psrs_resolve::resolve_program_partial_with_warnings(std::mem::take(&mut modules), options);
    warnings.extend(resolution_warnings(output.warnings));
    for error in output.errors {
        errors.push(ProgramDiagnostic {
            source: DiagnosticOrigin::Source(error.module),
            diagnostic: coded_diagnostic(
                "P3 resolve",
                error.error.span,
                error.error.error_code(),
                error.error.message(),
            ),
        });
    }
    output.modules.into_iter().flatten().collect()
}

fn resolve_program_lenient(
    sources: &[(&str, &str)],
) -> Result<(Vec<psrs_hir::Module>, Vec<ProgramWarning>), Vec<ProgramDiagnostic>> {
    let modules = lower_program_to_ast(sources)?;
    let options = psrs_resolve::ResolveOptions {
        tolerate_missing_modules: true,
    };
    match psrs_resolve::resolve_program_with_warnings(modules, options) {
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

fn lower_program_to_ast(
    sources: &[(&str, &str)],
) -> Result<Vec<psrs_ast::Module>, Vec<ProgramDiagnostic>> {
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
    if errors.is_empty() {
        Ok(modules)
    } else {
        Err(errors)
    }
}
