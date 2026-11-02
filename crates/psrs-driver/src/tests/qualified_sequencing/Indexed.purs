module Main where
import Prelude
import IxMonad as M
import IxApplicative as A

data Indexed (i :: Type) (j :: Type) a = Indexed a

instance indexedMonad :: M.IxMonad Indexed where
  pure = Indexed
  bind (Indexed value) next = case next value of
    Indexed result -> Indexed result

instance indexedFunctor :: A.IxFunctor Indexed where
  map f (Indexed value) = Indexed (f value)

instance indexedApplicative :: A.IxApplicative Indexed where
  pure = Indexed
  apply (Indexed f) (Indexed value) = Indexed (f value)

monadic :: Indexed Int String Int
monadic = M.do
  a <- (M.pure 20 :: Indexed Int Boolean Int)
  b <- (M.pure 22 :: Indexed Boolean String Int)
  (M.pure (a + b) :: Indexed String String Int)

applicative :: Indexed Int String Int
applicative = A.ado
  a <- (A.pure 20 :: Indexed Int Boolean Int)
  b <- (A.pure 22 :: Indexed Boolean String Int)
  in a + b

main :: Int
main = case monadic, applicative of
  Indexed x, Indexed y -> if x == 42 && y == 42 then 42 else 0
