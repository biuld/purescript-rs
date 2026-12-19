module Dependency where

class Token a where
  method :: a -> a

instance tokenInt :: Token Int where
  method 42 = 43
  method _ = 99
