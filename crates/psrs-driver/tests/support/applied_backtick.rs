pub struct Case {
    pub name: &'static str,
    pub source: &'static str,
    pub expected_error: Option<&'static str>,
}

pub const CASES: &[Case] = &[
    Case {
        name: "simple",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer _ _ = answer
g :: Int -> Int -> Int
g left _ = left
main :: Int
main = 42 `g` 0
"#,
    },
    Case {
        name: "applied",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer _ _ = answer
g :: Int -> Int -> Int
g left _ = left
main :: Int
main = 1 `f 42` 2
"#,
    },
    Case {
        name: "parenthesized",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer _ _ = answer
g :: Int -> Int -> Int
g left _ = left
main :: Int
main = 1 `(f 42)` 2
"#,
    },
    Case {
        name: "lambda-parenthesized",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer _ _ = answer
g :: Int -> Int -> Int
g left _ = left
main :: Int
main = 1 `(\left right -> 42)` 2
"#,
    },
    Case {
        name: "if-bare",
        expected_error: Some("ErrorParsingModule"),
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer _ _ = answer
g :: Int -> Int -> Int
g left _ = left
main :: Int
main = 1 `if true then f 42 else f 0` 2
"#,
    },
    Case {
        name: "if-parenthesized",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer _ _ = answer
g :: Int -> Int -> Int
g left _ = left
main :: Int
main = 1 `(if true then f 42 else f 0)` 2
"#,
    },
    Case {
        name: "let-bare",
        expected_error: Some("ErrorParsingModule"),
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer _ _ = answer
g :: Int -> Int -> Int
g left _ = left
main :: Int
main = 1 `let local = f 42 in local` 2
"#,
    },
    Case {
        name: "let-parenthesized",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer _ _ = answer
g :: Int -> Int -> Int
g left _ = left
main :: Int
main = 1 `(let local = f 42 in local)` 2
"#,
    },
    Case {
        name: "case-bare",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer _ _ = answer
g :: Int -> Int -> Int
g left _ = left
main :: Int
main = 1 `case true of
  true -> f 42
  false -> f 0` 2
"#,
    },
    Case {
        name: "case-parenthesized",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer _ _ = answer
g :: Int -> Int -> Int
g left _ = left
main :: Int
main = 1 `(case true of
  true -> f 42
  false -> f 0)` 2
"#,
    },
    Case {
        name: "local-shadow",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer _ _ = answer
g :: Int -> Int -> Int
g left _ = left
main :: Int
main = let f answer _ _ = answer in 1 `f 42` 2
"#,
    },
    Case {
        name: "annotated",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer _ _ = answer
g :: Int -> Int -> Int
g left _ = left
main :: Int
main = 1 `(f 42 :: Int -> Int -> Int)` 2
"#,
    },
    Case {
        name: "argument-order",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer 1 2 = answer
f _ _ _ = 0
g :: Int -> Int -> Int
g 42 answer = answer
g _ _ = 0
left :: forall a b. a -> b -> a
left a _ = a
right :: forall a b. a -> b -> b
right _ b = b
infixl 0 left as <+>
infixr 9 right as <*>
main :: Int
main = 1 `f 42` 2
"#,
    },
    Case {
        name: "mixed-fixities",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer 1 2 = answer
f _ _ _ = 0
g :: Int -> Int -> Int
g 42 answer = answer
g _ _ = 0
left :: forall a b. a -> b -> a
left a _ = a
right :: forall a b. a -> b -> b
right _ b = b
infixl 0 left as <+>
infixr 9 right as <*>
main :: Int
main = 0 <*> 1 `f 42` 2 <+> 9
"#,
    },
    Case {
        name: "operator-in-head",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer 1 2 = answer
f _ _ _ = 0
g :: Int -> Int -> Int
g 42 answer = answer
g _ _ = 0
left :: forall a b. a -> b -> a
left a _ = a
right :: forall a b. a -> b -> b
right _ b = b
infixl 0 left as <+>
infixr 9 right as <*>
main :: Int
main = 1 `f 0 <*> f 42` 2
"#,
    },
    Case {
        name: "chained",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer 1 2 = answer
f _ _ _ = 0
g :: Int -> Int -> Int
g 42 answer = answer
g _ _ = 0
left :: forall a b. a -> b -> a
left a _ = a
right :: forall a b. a -> b -> b
right _ b = b
infixl 0 left as <+>
infixr 9 right as <*>
main :: Int
main = 1 `f 42` 2 `g` 42
"#,
    },
    Case {
        name: "captured-lambda",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer 1 2 = answer
f _ _ _ = 0
g :: Int -> Int -> Int
g 42 answer = answer
g _ _ = 0
left :: forall a b. a -> b -> a
left a _ = a
right :: forall a b. a -> b -> b
right _ b = b
infixl 0 left as <+>
infixr 9 right as <*>
main :: Int
main = let answer = 42 in 1 `(\left right -> answer)` 2
"#,
    },
    Case {
        name: "operand-scope-does-not-leak",
        expected_error: Some("UnknownName"),
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer 1 2 = answer
f _ _ _ = 0
g :: Int -> Int -> Int
g 42 answer = answer
g _ _ = 0
left :: forall a b. a -> b -> a
left a _ = a
right :: forall a b. a -> b -> b
right _ b = b
infixl 0 left as <+>
infixr 9 right as <*>
main :: Int
main = (let inside answer _ _ = answer in 1) `inside 42` 2
"#,
    },
    Case {
        name: "bare-annotation",
        expected_error: Some("ErrorParsingModule"),
        source: r#"module Main where
f answer _ _ = answer
main :: Int
main = 1 `f 42 :: Int -> Int -> Int` 2
"#,
    },
    Case {
        name: "visible-type-application",
        expected_error: None,
        source: r#"module Main where
f :: forall @a. a -> Int -> Int -> a
f answer _ _ = answer
main :: Int
main = 1 `f @Int 42` 2
"#,
    },
    Case {
        name: "bad-head-kind",
        expected_error: Some("ExpectedType"),
        source: r#"module Main where
f answer _ _ = answer
main :: Int
main = 1 `(f 42 :: "bad")` 2
"#,
    },
    Case {
        name: "bare-lambda",
        expected_error: Some("ErrorParsingModule"),
        source: r#"module Main where
main :: Int
main = 1 `\left right -> 42` 2
"#,
    },
    Case {
        name: "left-hole",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer 1 2 = answer
f _ _ _ = 0
main = (_ `f 42` 2) 1
"#,
    },
    Case {
        name: "right-hole",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer 1 2 = answer
f _ _ _ = 0
main = (1 `f 42` _) 2
"#,
    },
    Case {
        name: "constructor-hole",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer 1 2 = answer
f _ _ _ = 0
data Pair = Pair Int Int
main = case (_ `Pair` 2) 42 of
  Pair a _ -> a
"#,
    },
    Case {
        name: "captured-head",
        expected_error: None,
        source: r#"module Main where
f :: Int -> Int -> Int -> Int
f answer 1 2 = answer
f _ _ _ = 0
main = let answer = 42 in (_ `(\left right -> answer)` 2) 1
"#,
    },
];

pub const PRODUCER: &str = "module Producer where\nmake :: Int -> Int -> Int -> Int\nmake answer 1 2 = answer\nmake _ _ _ = 0\n";
pub const FACADE: &str = "module Facade (module P) where\nimport Producer as P\n";
pub const IMPORTED: &str =
    "module Main where\nimport Facade as P\nmain :: Int\nmain = 1 `P.make 42` 2\n";
