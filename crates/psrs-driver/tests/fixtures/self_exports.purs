module Local where

import Dependency (imported)

value :: Int
value = 42

data Token = Token
newtype Wrapped = Wrapped Int
type Alias a = a

class Empty a
class Has a where
  member :: a -> a

foreign import data Opaque :: Type
foreign import foreignValue :: Int

infixr 5 imported as <+>
infixr 4 Wrapped as ^^^
infixr 0 type Function as ~>
