# Changelog

## 0.2.0

- `random_pop` shuffles the whole population; large ones were left mostly sorted.
- `random_pop` and `from_bytes` return `Option`: `None` for an empty seed, impossible fractions or a size that does not fit.
- `fractions` of an empty population is all zeros, not NaN.
- `flip` on 0 and `tunnel(0)` no longer count as changes.
- A hand-set state outside -1..1 no longer panics.
- `apply_neighbor_rule` also runs on rings of one or two cells.
- `flips` and `dwell` are documented as stopping at 255, which is what they do.
