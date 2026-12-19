use super::*;

#[test]
fn standalone_kind_binders_scope_over_data_newtype_and_synonym_definitions() {
    for definition in [
        "data D a = D (P k a)",
        "newtype D a = D (P k a)",
        "type D a = P k a",
    ] {
        let keyword = definition.split_whitespace().next().unwrap();
        check_ok(&format!(
            "module Main where\ndata P a b = P\n{keyword} D :: forall k. k -> Type\n{definition}\n"
        ));
    }
}

#[test]
fn standalone_kind_binders_do_not_escape_to_other_declarations_or_class_members() {
    for source in [
        "data D :: forall k. k -> Type\ndata D a = D\ntype Bad = k",
        "data D :: (forall k. k -> Type) -> Type\ndata D f = D k",
        "data P a b = P\nclass C :: forall k. k -> Constraint\nclass C a where\n  member :: P k a",
    ] {
        let errors = check(&format!("module Main where\n{source}\n"));
        assert!(
            codes(&errors).contains(&"UndefinedTypeVariable"),
            "{errors:?}"
        );
    }
}

#[test]
fn declaration_parameters_shadow_standalone_kind_binders() {
    let errors = check("module Main where\ndata D :: forall k. k -> Type\ndata D k = D k\n");
    assert!(codes(&errors).contains(&"KindsDoNotUnify"), "{errors:?}");
    assert!(
        !codes(&errors).contains(&"UndefinedTypeVariable"),
        "{errors:?}"
    );
}

#[test]
fn scoped_kind_variables_keep_their_declared_sorts() {
    let errors = check(
        "module Main where\ndata P (s :: Symbol) a = P\n\
         data D :: forall (k :: Type). k -> Type\ndata D a = D (P k a)\n",
    );
    assert!(codes(&errors).contains(&"KindsDoNotUnify"), "{errors:?}");
}
