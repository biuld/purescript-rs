module Main where
import Prelude
import LiteralCase0 as C0
import LiteralCase2 as C1
import LiteralCase5 as C2
import LiteralCase7 as C3
import LiteralCase8 as C4
import LiteralCase9 as C5
import LiteralCase16 as C6
import LiteralCase19 as C7
import LiteralCase20 as C8
import LiteralCase22 as C9
import LiteralCase23 as C10
import LiteralCase26 as C11
import LiteralCase27 as C12
import LiteralCase28 as C13
import LiteralCase31 as C14

-- Recursion keeps the compared values live across the runtime calling boundary.
opaque :: Int -> Int -> Int
opaque n value = if n == 0 then value else opaque (n - 1) value

-- Build the expected minimum using only independently valid bounded literals.
minimumExpected :: Int
minimumExpected = opaque 1 0 - opaque 1 2147483647 - opaque 1 1

isMinimum :: Int -> Boolean
isMinimum (-2147483648) = true
isMinimum _ = false

main :: Int
main = if (opaque 1 C0.main == 2147483647)
  && (opaque 1 C1.main == minimumExpected)
  && (opaque 1 C2.main == minimumExpected)
  && (opaque 1 C3.main == minimumExpected)
  && (opaque 1 C4.main == minimumExpected)
  && (opaque 1 C5.main == minimumExpected)
  && (opaque 1 C6.main == 42)
  && (opaque 1 C7.main == minimumExpected)
  && (opaque 1 C8.main == minimumExpected)
  && (opaque 1 C9.main == minimumExpected)
  && (opaque 1 C10.main == 42)
  && (opaque 1 C11.main == minimumExpected)
  && (opaque 1 C12.main == 42)
  && (opaque 1 C13.main == 42)
  && (opaque 1 C14.main == 0)
  && isMinimum (opaque 1 C1.main)
  && (negate (opaque 1 C1.main) == minimumExpected)
  then 42 else 0
