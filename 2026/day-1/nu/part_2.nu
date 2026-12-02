
def main []: string -> int {
  lines
  | uniq --count
  | sort-by count
  | first 3
  | record apply { value: {into int} }
  | get value
  | math product
}
