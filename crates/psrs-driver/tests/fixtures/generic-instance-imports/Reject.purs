module Main where

import Box (Box(..))
import Data.Generic.Rep (Constructor(..), Argument(..), to)

rep :: Constructor "Other" (Argument Int)
rep = Constructor (Argument 42)

main :: Box Int
main = to rep
