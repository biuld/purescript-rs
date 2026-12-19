use super::*;

#[test]
fn type_constructor_names_survive_selective_and_qualified_imports() {
    let producer = r"module Types (First(..), Shared(..)) where
data First = Shared Int
newtype Shared = Other Int
";
    for (import, prefix) in [
        ("import Types (First(..), Shared(..))", ""),
        ("import Types as T", "T."),
    ] {
        let consumer = format!(
            r"module Main where
{import}
left :: {prefix}First -> Int
left ({prefix}Shared n) = n
right :: {prefix}Shared -> Int
right ({prefix}Other n) = n
main = intAdd (left ({prefix}Shared 19)) (right ({prefix}Other 23))
"
        );
        let Some(output) = run_program_with_wasmtime(&[
            ("Types.purs", producer),
            ("Main.purs", consumer.as_str()),
        ]) else {
            return;
        };
        assert_eq!(output.status.code(), Some(42), "{output:?}");
    }
}
