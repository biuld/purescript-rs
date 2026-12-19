//! Implicit kind variables are quantified before explicit binders. A sort that
//! mentions a binder not yet in scope is `QuantificationCheckFailureInKind`.

use super::{check_env, codes, resolve_program};

const QUANTIFICATION: &str =
    include_str!("../../../../tests/upstream/failing/QuantificationCheckFailure.purs");

#[test]
fn an_implicit_kind_before_its_binder_is_rejected() {
    let modules = resolve_program(&[("Main.purs", QUANTIFICATION)]);
    let (environment, diagnostics) = check_env(&modules);
    assert!(
        codes(&diagnostics).contains(&"QuantificationCheckFailureInKind"),
        "{diagnostics:?}"
    );
    let declaration = modules[0]
        .types
        .iter()
        .find(|declaration| declaration.name == "T")
        .expect("T");
    assert!(
        environment.kind_scheme(declaration.id).is_none(),
        "an invalid provisional kind must not be published as checked"
    );
}

#[test]
fn a_polykinded_proxy_signature_stays_well_scoped() {
    let modules = resolve_program(&[(
        "Main.purs",
        "module Main where\n\
         data Proxy :: forall k. k -> Type\n\
         data Proxy a = Proxy\n\
         data Relate :: forall a (b :: a). a -> Proxy b -> Type\n\
         data Relate x y = Relate\n",
    )]);
    let (environment, diagnostics) = check_env(&modules);
    assert!(
        diagnostics.is_empty(),
        "a well-scoped signature was rejected: {diagnostics:?}"
    );
    let relate = modules[0]
        .types
        .iter()
        .find(|declaration| declaration.name == "Relate")
        .expect("Relate");
    let scheme = environment.kind_scheme(relate.id).expect("Relate's scheme");
    assert_eq!(scheme.binders.len(), scheme.variables.len());
    assert!(
        scheme
            .binders
            .iter()
            .all(|binder| scheme.variables.contains(&binder.variable)),
        "Relate should quantify only its explicit binders: {scheme:?}"
    );
}
