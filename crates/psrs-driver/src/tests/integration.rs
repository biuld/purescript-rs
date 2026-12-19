use super::*;

#[test]
fn compiles_a_direct_call_with_integer_arithmetic_to_valid_wasm_and_wat() {
    let source = "module Main where\nimport Prelude\nadd x y = x + y\nmain = add 40 2\n";
    let artifact = compile_source("Main.purs", source).unwrap();
    assert_eq!(&artifact.wasm[..8], b"\0asm\x0d\0\x01\0");
    assert!(artifact.wat.contains("(component"));
    assert!(artifact.wat.contains("i32.add"));
}

#[test]
fn unary_minus_calls_the_in_scope_negate_function_at_runtime() {
    let source = "module Main where\nimport Prelude\nnegate x = 0 - x\nmain = if -42 == negate 42 then 0 else 1\n";
    let artifact = compile_source("Main.purs", source).unwrap();
    assert!(artifact.wat.contains("i32.sub"));

    let Some(output) = run_with_wasmtime(source) else {
        eprintln!("skipping: wasmtime is not installed");
        return;
    };
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn compiles_character_literals_as_integer_valued_scalars() {
    let source = "module Main where\nchoose :: Char -> Int\nchoose x = 42\nmain = choose 'A'\n";
    let mir = lower_source_to_mir(source);
    let has_character_value = mir
        .functions
        .iter()
        .flat_map(|function| &function.blocks)
        .flat_map(|block| &block.instructions)
        .any(|instruction| {
            matches!(
                instruction,
                psrs_backend::mir::Instruction::Constant { value: 65, .. }
            )
        });
    assert!(has_character_value);
}

#[test]
fn compiles_number_literals_as_f64_scalars() {
    let source = "module Main where\nchoose :: Number -> Int\nchoose x = 42\nmain = choose 1.5\n";
    let mir = lower_source_to_mir(source);
    let has_number_value = mir
        .functions
        .iter()
        .flat_map(|function| &function.blocks)
        .flat_map(|block| &block.instructions)
        .any(|instruction| {
            matches!(
                instruction,
                psrs_backend::mir::Instruction::NumberConstant { value, .. } if value == "1.5"
            )
        });
    assert!(has_number_value);
}

#[test]
fn captures_number_values_in_closures() {
    let source = "module Main where\n\
        use :: Number -> Int\n\
        use x = 42\n\
        apply f y = f y\n\
        make :: Number -> Number -> Int\n\
        make x y = apply (\\z -> use x) y\n\
        main = make 1.5 2.0\n";
    let artifact = compile_source("Main.purs", source).unwrap();
    assert!(artifact.wat.contains("struct.new"));
    assert!(artifact.wat.contains("f64.const"));
    let Some(output) = run_with_wasmtime(source) else {
        eprintln!("skipping: wasmtime is not installed");
        return;
    };
    assert_eq!(output.status.code(), Some(42));
}

#[test]
fn compiles_if_expression_through_cfg_to_structured_wasm() {
    for (condition, expected) in [("true", 9), ("false", 2)] {
        let source = format!(
            "module Main where\n\
             apply :: (Boolean -> Int) -> Boolean -> Int\n\
             apply f condition = f condition\n\
             choose condition = if condition then 9 else 2\n\
             main = apply choose {condition}\n"
        );
        // Inspect the diamond at MIR lowering, and pass `choose` as a function
        // value so the current optimizer retains its runtime branch body.
        // The final encoding is free to choose any equivalent control flow.
        let mir = lower_source_to_mir(&source);
        let choose = mir
            .functions
            .iter()
            .find(|function| function.name == "choose")
            .expect("unoptimized choose function");
        assert!(choose.blocks.iter().any(|block| matches!(
            block.terminator,
            Some(psrs_backend::mir::Terminator::Branch { then_block, else_block, .. })
                if then_block != else_block
        )));
        let Some(output) = run_with_wasmtime(&source) else {
            return;
        };
        assert_eq!(
            output.status.code(),
            Some(expected),
            "{condition}: {output:?}"
        );
    }
}

#[test]
fn folds_top_level_scalar_references_to_constants() {
    // `intAdd` is the scalar integer primitive; the library `+` is a class
    // method and is not a constant-foldable scalar operation.
    let source = "module Main where\nanswer = 40\nmain = intAdd answer 2\n";
    let artifact = compile_source("Main.purs", source).unwrap();
    assert!(artifact.wat.contains("i32.const 42"));
}

#[test]
fn exposes_readable_core_and_backend_ir_dumps() {
    let source = "module Main where\nmain = 42\n";
    let compilation = compile_source_with_dumps("Main.purs", source).unwrap();
    for stage in ["core", "cc", "mir"] {
        assert!(
            compilation
                .dumps
                .get(stage)
                .is_some_and(|dump| !dump.is_empty())
        );
    }
    assert!(compilation.dumps.get("wasm").is_none());
}

#[test]
fn backend_stages_expose_core_after_p7() {
    let stages = crate::compile_main_stages("module Main where\nmain = 3\n").unwrap();
    let main = stages
        .core
        .declarations
        .iter()
        .find(|declaration| declaration.name == "main")
        .expect("linked Core retains main");
    assert_eq!(main.value.kind, psrs_core::ExprKind::Integer(3));
}

#[test]
fn emits_a_wasi_command_component() {
    let source = "module Main where\nmain = 7\n";
    let artifact = compile_source("Main.purs", source).unwrap();
    assert!(artifact.wat.contains("(component"));
    assert!(artifact.wat.contains("wasi:cli/run@0.2.12"));
    assert!(artifact.wat.contains("wasi:cli/exit@0.2.12"));
}

#[test]
fn typechecks_a_value_imported_from_another_module() {
    let a = ("A.purs", "module A where\nanswer :: Int\nanswer = 40\n");
    let b = (
        "B.purs",
        "module B where\nimport A\nmain = intAdd answer 2\n",
    );
    assert!(typecheck_program_sources(&[a, b]).is_ok());
}

#[test]
fn reports_a_cross_module_type_mismatch() {
    let a = (
        "A.purs",
        "module A where\nanswer :: String\nanswer = \"no\"\n",
    );
    let b = (
        "B.purs",
        "module B where\nimport A\nmain = intAdd answer 2\n",
    );
    let errors = typecheck_program_sources(&[a, b]).unwrap_err();
    assert!(!errors.is_empty());
}

#[test]
fn compiles_a_value_imported_from_another_module() {
    let a = ("A.purs", "module A where\nanswer :: Int\nanswer = 40\n");
    let b = (
        "B.purs",
        "module B where\nimport A\nmain = intAdd answer 2\n",
    );
    let artifact = compile_program_sources(&[a, b]).unwrap();
    assert!(artifact.wat.contains("i32.const 42"));
}

#[test]
fn gives_generated_functions_unique_symbols_across_linked_modules() {
    let a = (
        "A.purs",
        "module A where\nmakeA :: Int -> Int\nmakeA x = (\\ignored -> x) 0\n",
    );
    let b = (
        "B.purs",
        "module B where\nmakeB :: Int -> Int\nmakeB x = (\\ignored -> x) 0\n",
    );
    assert_eq!(a.1.find('\\'), b.1.find('\\'));
    let main = (
        "Main.purs",
        "module Main where\nimport A\nimport B\nmain = intAdd (makeA 11) (makeB 22)\n",
    );
    let core = lower_program_to_core(&[a, b, main]).expect("linking generated functions");
    let stages = psrs_backend::compile_with_stages(core).expect("lowering generated functions");
    let symbols = stages
        .cc
        .functions
        .iter()
        .map(|function| function.symbol)
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(symbols.len(), stages.cc.functions.len());
    let Some(output) = run_program_with_wasmtime(&[a, b, main]) else {
        eprintln!("skipping: wasmtime is not installed");
        return;
    };
    assert_eq!(output.status.code(), Some(33));
}

#[test]
fn compiles_multiple_user_sources_with_the_embedded_prelude() {
    let helper = ("Helper.purs", "module Helper where\nanswer = 40\n");
    let main = (
        "Main.purs",
        "module Main where\nimport Effect.Unsafe (unsafePerformEffect)\nimport Helper\nimport Prelude\nimport WASI.Console\nmain = let ignored = unsafePerformEffect (log \"linked\") in 0\n",
    );
    let artifact = compile_program_sources_with_prelude(&[helper, main]).unwrap();
    assert!(artifact.wat.contains("wasi:cli/stdout@0.2.12"));
}

#[test]
fn rejects_ambiguous_program_entries_instead_of_using_source_order() {
    let a = ("A.purs", "module A where\nmain = 1\n");
    let b = ("B.purs", "module B where\nmain = 2\n");
    let errors = compile_program_sources(&[a, b]).unwrap_err();
    assert_eq!(errors.len(), 2);
    assert!(errors.iter().all(|error| {
        error.diagnostic.stage == "P7 entry selection"
            && error
                .diagnostic
                .message
                .contains("multiple `main` declarations")
    }));
}

#[test]
fn attributes_backend_errors_to_their_declaring_module() {
    // A scalar cannot masquerade as array storage. Keep a genuine P8 rejection
    // in the second input so the diagnostic cannot default to source zero.
    let a = (
        "A.purs",
        "module A where\nforeign import \"psrs:intrinsic#__psrs_unsafe_coerce\" unsafeCoerce :: forall a b. a -> b\nmain :: Int\nmain = arrayLength (unsafeCoerce 1 :: Array Int)\n",
    );
    let b = ("B.purs", "module B where\nanswer = 0\n");
    let errors = compile_program_sources(&[b, a]).unwrap_err();
    assert!(
        errors.iter().any(|error| {
            error.source == DiagnosticOrigin::Source(1)
                && error.diagnostic.stage == "P8 closure conversion"
                && error
                    .diagnostic
                    .message
                    .contains("unsupported aggregate conversion between normalized runtime shapes")
        }),
        "{errors:?}"
    );
}

#[test]
fn runs_a_linked_program_when_wasmtime_is_available() {
    let a = ("A.purs", "module A where\nanswer :: Int\nanswer = 40\n");
    let b = (
        "B.purs",
        "module B where\nimport A\nmain = intAdd answer 2\n",
    );
    let Some(output) = run_program_with_wasmtime(&[a, b]) else {
        eprintln!("skipping: wasmtime is not installed");
        return;
    };
    assert_eq!(output.status.code(), Some(42));
}

#[test]
fn inlined_backend_errors_keep_the_callee_source_and_byte_range() {
    let main = (
        "Main.purs",
        "module Main where\nimport Helper (broken)\nmain = broken 42\n",
    );
    let helper = (
        "Helper.purs",
        "module Helper where\nforeign import \"psrs:intrinsic#__psrs_unsafe_coerce\" unsafeCoerce :: forall a b. a -> b\nbroken :: Int -> Int\nbroken n = arrayLength (unsafeCoerce n :: Array Int)\n",
    );
    let errors = compile_program_sources(&[main, helper]).unwrap_err();
    let error = errors
        .iter()
        .find(|error| error.diagnostic.stage == "P8 closure conversion")
        .expect("incompatible scalar/array representation must fail in P8");
    assert_eq!(error.source, DiagnosticOrigin::Source(1), "{errors:?}");
    let span = error.diagnostic.span;
    assert_eq!(
        &helper.1[span.start as usize..span.end as usize],
        "unsafeCoerce"
    );
    assert_eq!(span.source(), Some(psrs_span::SourceId(1)));
}

#[test]
fn inlined_backend_warnings_keep_the_original_alternative_source() {
    let main = (
        "Main.purs",
        "module Main where\nimport Helper (pick, opaque)\nmain = pick (opaque 1)\n",
    );
    let helper = (
        "Helper.purs",
        "module Helper where\nopaque n = if intEq n 0 then 0 else opaque (intSub n 1)\npick n = case n of\n  0 -> 40\n  0 -> 41\n  _ -> 42\n",
    );
    let artifact = compile_program_sources(&[main, helper]).expect("redundancy is a warning");
    let warning = artifact
        .warnings
        .iter()
        .find(|warning| {
            warning
                .diagnostic
                .message
                .contains("redundant case alternative")
        })
        .expect("inlined redundant alternative retains its warning");
    assert_eq!(warning.source, 1);
    let span = warning.diagnostic.span;
    assert_eq!(&helper.1[span.start as usize..span.end as usize], "0 -> 41");
    assert_eq!(span.source(), Some(psrs_span::SourceId(1)));
}
