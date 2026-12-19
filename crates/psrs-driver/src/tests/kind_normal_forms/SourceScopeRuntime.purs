module Main where

import Prelude

data P a = P Int

keep :: forall (k :: Type). forall (a :: k). P a -> P a
keep x = x

main :: Int
main = case keep (P 42 :: P Int) of
  P value -> value
