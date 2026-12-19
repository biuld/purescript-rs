module Producer where

import Prim.TypeError

class Foo a where
  foo :: a -> Int

instance neverFoo :: Fail (Text "no Foo") => Foo Int

held :: Fail (Text "no Foo") => Int
held = foo 0

main :: Int
main = 42
