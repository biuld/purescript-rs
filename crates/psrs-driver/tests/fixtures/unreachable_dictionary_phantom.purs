module Main where

import Prim.TypeError

class Phantom (a :: Type)

instance neverPhantom :: Fail (Quote a) => Phantom a

main :: Int
main = 42
