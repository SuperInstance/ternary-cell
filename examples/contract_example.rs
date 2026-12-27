// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use ternary_cell::{census, gamma, Cell};
    let cells = vec![Cell::pos(), Cell::neg(), Cell::zero(), Cell::pos()];
    assert_eq!(census(&cells), (1, 1, 2));
    assert_eq!(gamma(&cells), 1);
}
