module Main where

import Prim.TypeError

class Demand a where
  demand :: a -> Int

class Foo a where
  foo :: a -> Int
  bar :: Int -> a
  poly :: forall b. a -> b -> b

instance neverFoo :: (Fail (Text "no Foo"), Demand a) => Foo a

main :: Int
main = 42
