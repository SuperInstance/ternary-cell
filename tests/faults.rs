use ternary_cell::*;

// Lets these tests compile whether a population comes back bare or in an Option.
trait Built {
    fn built(self) -> Option<Vec<Cell>>;
}
impl Built for Vec<Cell> {
    fn built(self) -> Option<Vec<Cell>> {
        Some(self)
    }
}
impl Built for Option<Vec<Cell>> {
    fn built(self) -> Option<Vec<Cell>> {
        self
    }
}

#[test]
fn a_large_random_population_is_mixed_throughout() {
    let pop = random_pop(100_000, 0.5, 0.0, &mut Rng::new(1))
        .built()
        .unwrap();
    assert_eq!(census(&pop), (50_000, 0, 50_000));
    for part in pop.chunks(10_000) {
        let (neg, _, _) = census(part);
        assert!((4_700..5_300).contains(&neg), "{neg}");
    }
}

#[test]
fn an_empty_population_has_zero_fractions() {
    assert_eq!(fractions(&[]), (0.0, 0.0, 0.0));
}

#[test]
fn an_empty_seed_is_not_a_panic() {
    assert!(from_bytes(4, &[]).built().is_none());
}

#[test]
fn impossible_fractions_are_refused() {
    for (n, z) in [
        (f64::INFINITY, f64::INFINITY),
        (f64::NAN, 0.0),
        (-0.5, 0.0),
        (0.8, 0.8),
    ] {
        assert!(random_pop(10, n, z, &mut Rng::new(1)).built().is_none());
    }
}

#[test]
fn doing_nothing_is_not_counted_as_a_change() {
    let mut c = Cell::zero();
    c.tick();
    c.flip();
    assert_eq!((c.flips, c.dwell), (0, 1));
    assert!(!c.tunnel(0));
}

#[test]
fn a_hand_set_state_out_of_range_does_not_panic() {
    let mut c = Cell::zero();
    c.state = i8::MIN;
    assert_eq!(c.abs_charge(), 127);
    assert_eq!(abs_gamma(&[c]), 1);
    assert_eq!(census(&[c]), (1, 0, 0));
    c.flip();
    assert_eq!(c.state, 1);
}

#[test]
fn the_neighbor_rule_runs_on_tiny_rings() {
    let mut pop = vec![Cell::pos(), Cell::neg()];
    apply_neighbor_rule(&mut pop, |_, left, _| left);
    assert_eq!((pop[0].state, pop[1].state), (-1, 1));
}
