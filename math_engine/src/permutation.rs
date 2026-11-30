#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Permutation{
    mapping: Vec<usize>
}

impl Permutation {
    pub fn new(mapping: Vec<usize>) -> Self{
        todo!()
    }

    pub fn degree(&self) -> Option<usize> {

    }

    pub fn identity(n: usize) -> Self{
        todo!()
    }

    pub fn compose(&self, other: &Self) -> Self {
        todo!()
    }

    pub fn inverse(&self) -> Self {
        todo!()
    }

    pub fn order(&self) -> Option<usize>{

    }

    pub fn is_even(&self) -> Option<bool> {
        
    }
 }