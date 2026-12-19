use super::*;

#[test]
fn imports_the_wasi_umbrella_for_the_common_case() {
    // A program can `import WASI` and use the curated console, clock, and
    // random API without naming a focused module.
    let source = "module Main where\nimport Effect.Unsafe (unsafePerformEffect)\n\
        import Prelude\n\
        import WASI\n\
        main = let ignored = unsafePerformEffect (log \"umbrella\") in (unsafePerformEffect now) * 0\n";
    let artifact = compile_source("Main.purs", source).expect("the umbrella should compile");
    assert!(artifact.wat.contains("wasi:cli/stdout@0.2.12"));
    let Some(output) = run_with_wasmtime(source) else {
        eprintln!("skipping: wasmtime is not installed");
        return;
    };
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(output.stdout, b"umbrella\n");
}

#[test]
fn polls_a_resource_list_through_the_umbrella_when_wasmtime_is_available() {
    // `poll :: Array (Resource Pollable) -> Effect (Array Int)`: a resource
    // newtype as a non-byte list element must intern and lower.
    let source = "module Main where\nimport Effect.Unsafe (unsafePerformEffect)\n\
        import Prelude\n\
        import WASI\n\
        main = let waiter = unsafePerformEffect (subscribeDuration 0) in arrayLength (unsafePerformEffect (poll [waiter])) * 0\n";
    let artifact =
        compile_source("Main.purs", source).expect("a Resource list element should lower");
    assert!(artifact.wat.contains("wasi:io/poll@0.2.12"));
    let Some(output) = run_with_wasmtime(source) else {
        eprintln!("skipping: wasmtime is not installed");
        return;
    };
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

#[test]
fn umbrella_enum_types_share_identity_with_focused_constructors() {
    let source = "module Main where\nimport WASI (FileError)\n\
        import WASI.FileSystem as FS\n\
        classify :: FileError -> Int\n\
        classify FS.Access = 42\n\
        classify _ = 0\n\
        main = classify FS.Access\n";
    let Some(output) = run_with_wasmtime(source) else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}

#[test]
fn umbrella_keeps_colliding_enum_constructors_in_focused_modules() {
    let source = "module Main where\nimport WASI (FileError(..))\nmain = Access\n";
    let errors = compile_source("Main.purs", source)
        .expect_err("the umbrella exposes the enum type, not colliding constructors");
    assert!(
        errors
            .iter()
            .any(|error| error.stage == "P3 resolve" && error.code == Some("UnknownName")),
        "{errors:?}"
    );
}
