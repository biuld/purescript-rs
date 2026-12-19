use super::*;

#[test]
fn a_type_bound_at_a_rigid_kind_cannot_be_used_as_a_function_parameter() {
    let errors =
        check("module Main where\nkeep :: forall (k :: Type) (a :: k). a -> a\nkeep x = x\n");
    assert!(codes(&errors).contains(&"KindsDoNotUnify"), "{errors:?}");
}

#[test]
fn a_type_bound_at_a_rigid_kind_cannot_instantiate_a_monomorphic_constructor() {
    let errors = check(
        "module Main where\ndata P (a :: Type) = P\n\
         keep :: forall (k :: Type) (a :: k). P a -> P a\nkeep x = x\n",
    );
    assert!(codes(&errors).contains(&"KindsDoNotUnify"), "{errors:?}");
}

#[test]
fn dependent_binders_preserve_value_identity_through_nested_foralls_and_shadowing() {
    for signature in [
        "forall (k :: Type) (a :: k). P a -> P a",
        "forall (k :: Type). forall (a :: k). P a -> P a",
        "forall (k :: Type) (a :: k). (forall k. P k -> P k) -> P a -> P a",
        "forall (k :: Type) (a :: k). P ((a) :: k) -> P a",
    ] {
        check_ok(&format!(
            "module Main where\ndata P a = P\nkeep :: {signature}\nkeep x = x\n"
        ));
    }
}

#[test]
fn ascriptions_read_the_bound_type_value_instead_of_its_kind() {
    let errors = check(
        "module Main where\ndata P a = P\n\
         keep :: forall (k :: Type) (a :: k). P ((a) :: Type) -> P a\nkeep x = x\n",
    );
    assert!(codes(&errors).contains(&"KindsDoNotUnify"), "{errors:?}");
}

#[test]
fn declaration_parameter_annotations_do_not_bind_visible_parameters_early() {
    for declaration in ["data D k (a :: k) = D", "type D k (a :: k) = Int"] {
        let errors = check(&format!("module Main where\n{declaration}\n"));
        assert!(
            codes(&errors).contains(&"UndefinedTypeVariable"),
            "{errors:?}"
        );
    }
}

#[test]
fn a_synonym_cannot_generalize_a_source_variable_from_an_inner_forall() {
    let errors = check("module Main where\ntype D f = forall (k :: Type) (a :: k). f a\n");
    assert!(
        codes(&errors).contains(&"VisibleQuantificationCheckFailureInType"),
        "{errors:?}"
    );
    for declaration in [
        "data D f = D (forall (k :: Type) (a :: k). f a)",
        "type D f = forall a. f a",
        "type D (f :: forall k. k -> Type) = forall (k :: Type) (a :: k). f a",
    ] {
        check_ok(&format!("module Main where\n{declaration}\n"));
    }
}
