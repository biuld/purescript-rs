//! Imported provisional kinds must be inferred before another group instantiates them.

use super::*;
use crate::Kind;

const PARENT: (&str, &str) = (
    "Parent.purs",
    "module Parent where\nclass C a where\n  member :: a -> Int\n",
);
const CHILD: (&str, &str) = (
    "Child.purs",
    "module Child where\nimport Parent\nclass C a <= D a\n",
);

#[test]
fn inferred_superclass_parameter_sorts_do_not_depend_on_module_input_order() {
    for sources in [[CHILD, PARENT], [PARENT, CHILD]] {
        let modules = resolve_program(&sources);
        let (environment, errors) = check_env(&modules);
        assert!(errors.is_empty(), "{errors:?}");
        let child = modules.iter().find(|m| m.name == "Child").unwrap();
        let id = child.types[0].id;
        let scheme = environment.kind_scheme(id).unwrap();
        assert_eq!(
            scheme.kind,
            Kind::Function(
                Box::new(crate::type_kind()),
                Box::new(crate::constraint_kind())
            )
        );
        assert!(scheme.variables.is_empty());
    }
}

#[test]
fn imported_superclass_kind_conflicts_are_rejected_before_generalization() {
    let child = (
        "Child.purs",
        "module Child where\nimport Parent\nclass D :: Symbol -> Constraint\nclass C a <= D a\n",
    );
    for sources in [[child, PARENT], [PARENT, child]] {
        let modules = resolve_program(&sources);
        let (_, errors) = check_env(&modules);
        let child = modules.iter().find(|m| m.name == "Child").unwrap();
        assert!(
            errors
                .iter()
                .any(|e| e.origin == child.id && e.code == "KindsDoNotUnify"),
            "{errors:?}"
        );
    }
}
