

# input: rybryb (moved: 16) -> rrbbyy (moved: 32)
def main []: string -> int {
  str trim
  | split chars
  | group-by
  | get r? v? b? g? y? o?
  | compact
  | flatten
  | reduce --fold {pattern: ['r', 'o', 'y', 'g', 'b', 'v'], moved: 0} {|ins, state|
      $state.pattern
      | skip 1
      | take until {$in == $ins}
      | length
      | $in + 1
      | let moved
      | {
        pattern: (($state.pattern | skip $moved) ++ ($state.pattern | take $moved)),
        moved: ($state.moved + $moved),
      }
  }
  | get moved
}

