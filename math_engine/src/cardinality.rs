#[derive(Debug, Clone, PartialEq)]
pub enum Cardinality {
    Finite(usize),
    CountablyInfinite,
    UncountablyInfinite,
}