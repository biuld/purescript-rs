mod resolver;

pub use resolver::{
    ProgramError, ProgramResolution, ProgramWarning, ResolveError, ResolveErrorKind,
    ResolveOptions, ResolveWarning, bootstrap_externals, compiler_provided_module, resolve_module,
    resolve_module_with_externals, resolve_program, resolve_program_partial,
    resolve_program_partial_with_warnings, resolve_program_with_options,
    resolve_program_with_warnings,
};
pub mod scope;
