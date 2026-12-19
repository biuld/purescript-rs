use super::*;

fn guarded_rows(rows: usize) -> String {
    let mut source = String::from(
        "module Main where\ndata Maybe a = Nothing | Just a\nf :: Array Int -> Int\nf [] = 0\n",
    );
    for width in 1..=rows {
        let fields = (0..width).map(|i| format!("m{i}")).collect::<Vec<_>>();
        let guards = (0..width)
            .map(|i| format!("Just x{i} <- Just m{i}"))
            .collect::<Vec<_>>();
        source.push_str(&format!(
            "f [{}] | {} = x{}\n",
            fields.join(", "),
            guards.join(", "),
            width - 1
        ));
    }
    source.push_str("f _ = 41\nmain :: Int\nmain = f [42]\n");
    source
}

#[test]
fn guard_helpers_do_not_parameterize_the_remaining_suffix() {
    let source = guarded_rows(6);
    let hir = resolve_program_sources(&[("Main.purs", source.as_str())])
        .unwrap()
        .remove(0);
    let normalized = psrs_desugar::desugar_module(hir).unwrap();
    normalized.verify_normalized().unwrap();
    let mut expr = &normalized
        .declarations
        .iter()
        .find(|d| d.name == "f")
        .unwrap()
        .value;
    while let psrs_hir::ExprKind::Lambda { body, .. } = &expr.kind {
        expr = body;
    }
    let mut helpers = 0;
    while let psrs_hir::ExprKind::Let { bindings, body } = &expr.kind {
        for binding in bindings {
            if binding.binder.name.starts_with("$psrs_guard_fallthrough_") {
                helpers += 1;
                let psrs_hir::ExprKind::Lambda { body, .. } = &binding.value.kind else {
                    panic!("a fallthrough must remain delayed");
                };
                assert!(
                    !matches!(body.kind, psrs_hir::ExprKind::Lambda { .. }),
                    "a fallthrough helper needs only its delay token, not suffix functions"
                );
            }
        }
        expr = body;
    }
    assert_eq!(helpers, 8);
    let psrs_hir::ExprKind::Case { branches, .. } = &expr.kind else {
        panic!("the source case must remain after helper bindings");
    };
    for branch in &branches[1..] {
        assert!(
            matches!(branch.value.kind, psrs_hir::ExprKind::Application(..)),
            "source rows must call shared helpers instead of duplicating guarded bodies"
        );
    }
}

#[test]
fn many_guarded_rows_compile_and_execute_the_selected_value() {
    let source = guarded_rows(14);
    let Some(output) = run_with_wasmtime(&source) else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}

#[test]
fn guard_fallthrough_closures_capture_across_many_failed_rows() {
    let prefix = "module Main where\ndata Maybe a = Nothing | Just a\npick :: Int -> Maybe Int\npick 0 = Nothing\npick value = Just value\nchoose :: Int -> Int -> Int\n";
    let mut source = prefix.to_owned();
    for _ in 0..14 {
        source.push_str("choose captured input | Nothing <- pick input = 0\n");
    }
    source.push_str("choose captured _ = captured\nmain :: Int\n");
    for (input, expected) in [(1, 42), (0, 0)] {
        let program = format!("{source}main = choose 42 {input}\n");
        let Some(output) = run_with_wasmtime(&program) else {
            return;
        };
        assert_eq!(output.status.code(), Some(expected), "{input}: {output:?}");
    }
}
