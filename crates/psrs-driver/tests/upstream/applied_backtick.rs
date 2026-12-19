use super::*;

fn compare(name: &str, source: &str, expected: Option<&str>) {
    let sources = [("Main.purs", source)];
    if purs_available() {
        let native = purs_sources_output(&format!("applied-backtick-{name}"), &sources);
        assert_eq!(
            native.status.success(),
            expected.is_none(),
            "{name}: {native:?}"
        );
        if let Some(code) = expected {
            assert!(
                purs_error_codes(&native).iter().any(|found| found == code),
                "{native:?}"
            );
        }
    }
    match expected {
        None => psrs_driver::check_program(&sources)
            .unwrap_or_else(|errors| panic!("{name}: {errors:?}")),
        Some(code) => {
            let errors = psrs_driver::check_program(&sources)
                .expect_err("native rejection must remain rejected");
            assert!(
                errors
                    .iter()
                    .all(|error| error.diagnostic.code == Some(code)),
                "{name}: {errors:?}"
            );
        }
    }
}

#[path = "../support/applied_backtick.rs"]
mod cases;

#[test]
fn native_source_cases() {
    for case in cases::CASES {
        compare(case.name, case.source, case.expected_error);
    }
}

#[test]
fn qualified_applied_function_resolves_through_a_facade() {
    let sources = [
        ("Producer.purs", cases::PRODUCER),
        ("Facade.purs", cases::FACADE),
        ("Main.purs", cases::IMPORTED),
    ];
    if purs_available() {
        let native = purs_sources_output("applied-backtick-imported", &sources);
        assert!(native.status.success(), "{native:?}");
    }
    psrs_driver::check_program(&sources).unwrap();
}
