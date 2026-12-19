module Main where
import Prelude
import KindCase0 as C0
import KindCase1 as C1
import KindCase2 as C2
import KindCase3 as C3
import KindCase4 as C4
import KindCase5 as C5
import KindCase9 as C9
import KindCase10 as C10
import KindCase12 as C12
import KindCase16 as C16
import KindCase17 as C17
import KindCase18 as C18
import KindCase19 as C19
import KindCase25 as C25
import KindCase26 as C26
import KindCase28 as C28

main :: Int
main = if
  C0.main == 42 &&
  C1.main == 42 &&
  C2.main == 42 &&
  C3.main == 42 &&
  C4.main == 42 &&
  C5.main == 42 &&
  C9.main == 42 &&
  C10.main == 42 &&
  C12.main == 42 &&
  C16.main == 42 &&
  C17.main == 42 &&
  C18.main == 42 &&
  C19.main == 42 &&
  C25.main == 42 &&
  C26.main == 42 &&
  C28.main == 42
  then 42
  else 0
