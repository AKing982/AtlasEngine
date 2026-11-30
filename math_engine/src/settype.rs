use std::ops::RangeInclusive;

#[derive(Debug, Clone, PartialEq)]
pub enum SetType<T>{
    Finite(Vec<T>),
    Infinite,
    Integers,
    IntegerRange(RangeInclusive<i32>),
}