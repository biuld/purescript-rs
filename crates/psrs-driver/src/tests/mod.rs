use super::*;
use crate::program::lower_program_to_core;
use std::sync::atomic::{AtomicU32, Ordering};

static WASM_ARTIFACT_COUNTER: AtomicU32 = AtomicU32::new(0);

mod applied_backtick;
mod assertions;
mod closure_protocol;
mod coercion;
mod control_boundary;
mod control_carriers;
mod control_costs;
mod control_regressions;
mod data_function;
mod data_tuple;
mod declaration_calls;
mod deriving;
mod diagnosis_trace;
mod effect_exception;
mod exceptions_as_effects;
mod foldable;
mod functor;
mod generic_newtypes;
mod given_scope;
mod guard_coverage;
mod guard_helpers;
mod integer_literals;
mod intrinsic_contracts;
mod kind_normal_forms;
mod let_constraints;
mod library_foreign;
mod local_signatures;
mod namespace_bindings;
mod namespace_collisions;
mod number_abs;
mod number_acos;
mod number_asin;
mod number_atan;
mod number_atan2;
mod number_decimal;
mod number_elementary;
mod number_rounding;
mod number_sqrt;
mod number_trunc;
mod operators;
mod orphan_instances;
mod partial_application;
mod primitive_foreign;
mod qualified_sequencing;
mod record_storage;
mod runtime_storage;
mod scalars;
mod scope_warnings;
mod self_exports;
mod semigroup;
mod show;
mod uninhabited;
mod unreachable_instances;

fn lower_source_to_mir(source: &str) -> psrs_backend::mir::Module {
    let backend_input = crate::lower_main_to_cc(source).expect("Core should lower to CC");
    psrs_backend::mir::lower_module_with_bindings(
        backend_input.cc,
        backend_input.externals,
        psrs_backend::TargetCapabilities::default(),
    )
    .expect("CC should lower to MIR")
    .0
}

fn run_with_wasmtime(source: &str) -> Option<std::process::Output> {
    run_with_wasmtime_args(source, &[])
}

/// Reports whether Wasmtime can be run. Returns `None` when it cannot, unless
/// `PSRS_REQUIRE_WASMTIME` is set, in which case a missing toolchain is a
/// failure rather than a skip. Every execution helper goes through this one
/// check, so no helper can silently skip under the required baseline.
fn wasmtime_available() -> Option<()> {
    let version = std::process::Command::new("wasmtime")
        .arg("--version")
        .output();
    let usable = matches!(&version, Ok(output) if output.status.success());
    if !usable {
        if std::env::var("PSRS_REQUIRE_WASMTIME").as_deref() == Ok("1") {
            panic!("PSRS_REQUIRE_WASMTIME=1 but wasmtime is not usable: {version:?}");
        }
        return None;
    }
    Some(())
}

/// The engine stack limit every budget-dependent execution pins (EH-15): the
/// wasmtime CLI's `-W max-wasm-stack=N`, in bytes. Passed explicitly rather
/// than left to the engine default, so the budget-above-limit hazard cannot
/// hide behind a moved engine default; the pinned 512 KiB was measured equal
/// to wasmtime 48.0.1's default. The budget slice's runtime evidence runs
/// through `psrs-backend`'s own runner, which pins the same value.
const PINNED_MAX_WASM_STACK: u32 = 524_288;

/// Runs a compiled program artifact under Wasmtime with the pinned engine
/// stack limit (EH-15): no argv, no stdin, no preopens.
fn run_artifact_with_wasmtime(wasm: &[u8]) -> std::process::Output {
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("psrs-{}-{id}.wasm", std::process::id()));
    std::fs::write(&path, wasm).unwrap();
    let output = std::process::Command::new("wasmtime")
        .arg("run")
        .arg("-W")
        .arg(format!("max-wasm-stack={PINNED_MAX_WASM_STACK}"))
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&path);
    output
}

/// Runs a compiled multi-module program under Wasmtime.
fn run_program_with_wasmtime(sources: &[(&str, &str)]) -> Option<std::process::Output> {
    wasmtime_available()?;
    let artifact = compile_program_sources(sources).unwrap();
    Some(run_artifact_with_wasmtime(&artifact.wasm))
}

/// Runs a compiled multi-module program under Wasmtime with the trusted
/// prelude prepended.
fn run_program_with_prelude_wasmtime(sources: &[(&str, &str)]) -> Option<std::process::Output> {
    wasmtime_available()?;
    let artifact = compile_program_sources_with_prelude(sources).unwrap();
    Some(run_artifact_with_wasmtime(&artifact.wasm))
}

fn run_with_wasmtime_args(source: &str, args: &[&str]) -> Option<std::process::Output> {
    run_wasmtime(source, args, None)
}

/// Runs a compiled program under Wasmtime, feeding `input` to the guest's
/// standard input. Used by the stream `read` wrappers.
fn run_with_wasmtime_stdin(source: &str, input: &[u8]) -> Option<std::process::Output> {
    run_wasmtime(source, &[], Some(input))
}

fn run_wasmtime(source: &str, args: &[&str], input: Option<&[u8]>) -> Option<std::process::Output> {
    run_wasmtime_with_dirs(source, args, input, &[])
}

/// Runs a compiled program under Wasmtime with host directories exposed to the
/// guest. Each `(host, guest)` pair becomes a `--dir host::guest` preopen.
fn run_wasmtime_with_dirs(
    source: &str,
    args: &[&str],
    input: Option<&[u8]>,
    dirs: &[(std::path::PathBuf, &str)],
) -> Option<std::process::Output> {
    wasmtime_available()?;
    use std::io::Write;
    if let Some(path) = std::env::var_os("PSRS_DUMP_CC") {
        let compilation = crate::compile_source_with_dumps("Main.purs", source).unwrap();
        std::fs::write(path, compilation.dumps.cc).unwrap();
    }
    let artifact = compile_source("Main.purs", source).unwrap();
    if let Some(path) = std::env::var_os("PSRS_DUMP_WAT") {
        std::fs::write(path, &artifact.wat).unwrap();
    }
    let id = WASM_ARTIFACT_COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("psrs-{}-{id}.wasm", std::process::id()));
    std::fs::write(&path, &artifact.wasm).unwrap();
    let mut command = std::process::Command::new("wasmtime");
    command.arg("run");
    command
        .arg("-W")
        .arg(format!("max-wasm-stack={PINNED_MAX_WASM_STACK}"));
    for (host, guest) in dirs {
        command
            .arg("--dir")
            .arg(format!("{}::{}", host.display(), guest));
    }
    command.arg(&path).args(args);
    let output = match input {
        None => command.output().unwrap(),
        Some(input) => {
            command
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped());
            let mut child = command.spawn().unwrap();
            child
                .stdin
                .take()
                .expect("stdin is piped")
                .write_all(input)
                .unwrap();
            child.wait_with_output().unwrap()
        }
    };
    let _ = std::fs::remove_file(&path);
    Some(output)
}

mod backend;
mod declarations;
mod integration;
mod kinds;
mod long_expression;
mod resolution;
mod typecheck;
mod wasi;

mod adt_template_storage;
mod adts;

mod pattern_matching_audit;

mod source_evidence;

mod arrays;

mod records;
mod row_multiplicity;

mod functions;
mod guard_let;
mod guards;

mod module_loader;
mod native_representation;

mod library_types;

mod tail_calls;

mod exception_handling;

mod control_exception_bridge;
mod exception_library;

mod symbol_reflection;

mod recursive_closures;
mod recursive_initialization;
