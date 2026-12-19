module Data.Generic.Rep where

data NoConstructors
data NoArguments = NoArguments
newtype Argument a = Argument a
data Product a b = Product a b
data Sum a b = Inl a | Inr b
newtype Constructor (name :: Symbol) a = Constructor a

class Generic t rep | t -> rep where
  from :: t -> rep
  to :: rep -> t
