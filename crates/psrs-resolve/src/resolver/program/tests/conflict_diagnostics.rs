use super::*;

#[test]
fn scope_conflicts_are_reported_for_each_failing_declaration() {
    for qualified in [false, true] {
        let first = module("A", vec![], None, vec![value("thing", integer("1"))]);
        let second = module("B", vec![], None, vec![value("thing", integer("2"))]);
        let imports = if qualified {
            vec![import_as("A", "Q"), import_as("B", "Q")]
        } else {
            vec![import("A"), import("B")]
        };
        let reference_name = if qualified { "Q.thing" } else { "thing" };
        let main = module(
            "Main",
            imports,
            None,
            vec![
                value("first", reference(reference_name)),
                value("second", reference(reference_name)),
            ],
        );
        let errors = resolve_program(vec![first, second, main]).unwrap_err();
        assert_eq!(errors.len(), 2, "qualified={qualified}: {errors:?}");
        assert!(
            errors
                .iter()
                .all(|error| error.module == 2
                    && error.error.kind == ResolveErrorKind::ScopeConflict)
        );
    }
}
