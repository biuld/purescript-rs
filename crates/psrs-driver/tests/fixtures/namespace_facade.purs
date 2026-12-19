module Local (module D, module Local) where

import Dependency as D

data Token a = LocalToken a
