module Main where
import Prelude
import SequencingCase0 as C0
import SequencingCase1 as C1
import SequencingCase2 as C2
import SequencingCase3 as C3
import SequencingCase4 as C4
import SequencingCase5 as C5
import SequencingCase6 as C6
import SequencingCase8 as C8
import SequencingCase9 as C9
import SequencingCase10 as C10
import SequencingCase13 as C13
import SequencingCase16 as C16
import SequencingCase17 as C17
import SequencingCase18 as C18
import SequencingCase20 as C20
import SequencingCase23 as C23
import SequencingCase24 as C24

main :: Int
main = if C0.main == 42
  && C1.main == 42
  && C2.main == 42
  && C3.main == 42
  && C4.main == 42
  && C5.main == 42
  && C6.main == 42
  && C8.main == 42
  && C9.main == 42
  && C10.main == 42
  && C13.main == 42
  && C16.main == 43
  && C17.main == 44
  && C18.main == 42
  && C20.main == 42
  && C23.main == 43
  && C24.main == 43
  then 42 else 0
