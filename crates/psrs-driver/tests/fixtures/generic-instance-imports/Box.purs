module Box (Box(..)) where

import Data.Generic.Rep (class Generic)

data Box a = Box a
derive instance genericBox :: Generic (Box a) _
