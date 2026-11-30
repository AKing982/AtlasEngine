use std::ops::{Add, Mul, Rem, Sub};
use crate::binaryop::BinaryOp;
use crate::cardinality::Cardinality;
use crate::coset_type::CosetType;
use crate::coset_type::CosetType::Right;
use crate::coset_type::CosetType::Left;
use crate::mathset::MathSet;
use crate::set_type::SetType;

pub struct Group<T> {
    collection: MathSet<T>,
    binary_opt: BinaryOp<T>
}

impl<T> Group<T>
where T: PartialEq
       + Clone
       + Add<Output = T>
       + Sub<Output = T>
       + Mul<Output = T>
       + Rem<Output = T>,
{
    pub fn new(collection: MathSet<T>, binary_opt: BinaryOp<T>) -> Self {
        Self{
            collection,
            binary_opt
        }
    }

    pub fn operate(&self, a: &T, b: &T) -> T {
        match &self.binary_opt {
            BinaryOp::Addition => a.clone() + b.clone(),
            BinaryOp::Subtraction => a.clone() - b.clone(),
            BinaryOp::Multiplication => a.clone() * b.clone(),
            BinaryOp::ModularAddition(n) => {
                (a.clone() + b.clone()) % n.clone()
            }
            BinaryOp::ModularMultiplication(n) => {
                (a.clone() * b.clone()) % n.clone()
            }
            BinaryOp::Composition => {
                todo!()
            }
        }
    }

    pub fn order(&self) -> Cardinality {
        self.collection.cardinality()
    }

    pub fn is_closed(&self) -> Option<bool> {
        match self.collection.elements() {
            Some(elements) => {
                Some(elements.iter().all(
                    |a| {
                        elements.iter().all(|b| {
                            let result = self.operate(a, b);
                            self.collection.contains(&result)
                        })
                    }
                ))
            }
            None => None,
        }
    }

    pub fn is_associative(&self) -> Option<bool> {
        match self.collection.set_type(){
            SetType::Finite(elements) => {
                Some(elements.iter().all(|a| {
                    elements.iter().all(|b| {
                        elements.iter().all(|c| {
                            let ab = self.operate(a,b);
                            let bc = self.operate(c,b);
                            self.operate(&ab, c) == self.operate(a, &bc)
                        })
                    })
                }))
        }
            SetType::Integers | SetType::IntegerRange(_) => {
                match &self.binary_opt {
                    BinaryOp::Addition => Some(true),
                    BinaryOp::Multiplication => Some(true),
                    _ => None,
                }
            }
            SetType::Infinite => None,
        }
    }

    pub fn is_identity(&self, element: &T) -> Option<bool> {
        match &self.collection.set_type(){
            SetType::Finite(elements) => {
                if !elements.contains(element) {
                    return Some(false);
                }
                Some(elements.iter().all(|a| {
                    self.operate(a, element) == *a &&
                    self.operate(element, a) == *a
                }))
            }
            _ => None,
        }
    }

    pub fn identity(&self) -> Option<T> {
        let elements = self.collection.elements()?;
        elements.iter()
            .find(|e| self.is_identity(*e) == Some(true))
            .cloned()
    }

    pub fn inverse(&self, element: &T) -> Option<T> {
        let elements = self.collection.elements()?;
        if !elements.contains(element) {
            return None
        }
        let identity = self.identity()?;
        elements.iter()
            .find(|b| {
                self.operate(element, *b) == identity &&
                self.operate(*b, element) == identity
            })
        .cloned()
    }

    pub fn is_group(&self) -> Option<bool> {
        let elements = self.collection.elements()?;
        if elements.is_empty(){
            return Some(false);
        }
        if !self.is_closed()?{
            return Some(false);
        }
        if !self.is_associative()?{
            return Some(false);
        }
        if self.identity().is_none(){
            return Some(false);
        }
        Some(elements.iter().all(|a| {
            self.inverse(a).is_some()
        }))
    }

    pub fn generate(&self, generator: &T) -> Option<MathSet<T>> {
        let elements = self.collection.elements()?;
        if self.is_group() != Some(true){
            return None
        }
        if !elements.contains(generator){
            return None
        }
        let identity = self.identity()?;
        let mut generated = vec![identity.clone()];
        let mut current = identity;
        for _ in 0..elements.len(){
            current = self.operate(&current, generator);
            if generated.contains(&current){
                break;
            }
            generated.push(current.clone());
        }
        Some(MathSet::new(generated))
    }

    pub fn is_cyclic(&self) -> Option<bool> {
        if !self.is_group()? {
            return Some(false);
        }
        let elements = self.collection.elements()?;
        Some(elements.iter().any(|g| {
            match self.generate(g) {
                Some(generated) => {
                    generated.cardinality() == self.order()
                }
                None => false,
            }
        }))
    }

    pub fn is_abelian(&self) -> Option<bool> {
        match &self.collection.set_type(){
            SetType::Finite(elements) => {
                Some(elements.iter().all(|a| {
                    elements.iter().all(|b| {
                        let ab = self.operate(a,b);
                        let ba = self.operate(b,a);
                        ab == ba
                    })
                }))
            }
            _ => {None}
        }
    }

    pub fn is_subgroup(&self, other: &Self) -> Option<bool> {
        match (self.collection.set_type(), other.collection.set_type()){
            (SetType::Finite(a), SetType::Finite(b)) => {
                if a.is_empty() {
                    return Some(false);
                }
                if self.binary_opt != other.binary_opt {
                    return Some(false);
                }
                if !a.iter().all(|x| b.contains(x)){
                    return Some(false);
                }
                self.is_closed()
            }
            _ => {None}
        }
    }

    pub fn is_normal_subgroup(&self, other: &Self) -> Option<bool> {
        if !self.is_subgroup(other)? {
            return Some(false)
        }
        if other.is_abelian() == Some(true){
            return Some(true)
        }
        match (self.collection.set_type(), other.collection.set_type()){
            (SetType::Finite(a), SetType::Finite(b)) => {
                Some(a.iter().all(|h| {
                    b.iter().all(|g| {
                        let g_inv = other.inverse(g).unwrap();
                        let gh = other.operate(g, h);
                        let result = self.operate(&gh, &g_inv);
                        if !a.contains(&result){
                            return false
                        }
                        a.contains(&result)
                    })
                }))
            }
            _ => {None}
        }
    }

    pub fn coset(&self, subgroup: &Self, element: &T, coset_type: CosetType) -> Option<MathSet<T>> {
        if !subgroup.is_subgroup(self)?{
            return None
        }
        let elements = self.collection.elements()?;
        if !elements.contains(element){
            return None
        }
        match subgroup.collection.set_type(){
            SetType::Finite(elements) => {
                let coset: Vec<T> = elements.iter()
                    .map(|h| {
                        match coset_type {
                            Left => self.operate(element, h),
                            Right => self.operate(h, element),
                        }
                    })
                    .collect();
                Some(MathSet::new(coset))
            }
            _ => {None}
        }
    }

    pub fn subgroup_order(&self, subgroup: &Self) -> Option<Cardinality> {
        if !subgroup.is_subgroup(self)? {
            return None
        }
        Some(subgroup.order())
    }

    pub fn subgroup_index(&self, subgroup: &Self) -> Option<Cardinality> {
        if !subgroup.is_subgroup(self)? {
            return None
        }
        match (self.order(), subgroup.order()){
            (Cardinality::Finite(a), Cardinality::Finite(b)) => {
                Some(Cardinality::Finite(a / b))
            }
            _ => {None}
        }
    }

    pub fn cosets(&self, subgroup: &Self, coset_type: CosetType) -> Option<Vec<MathSet<T>>> {
        let group_elements = self.collection.elements()?;
        let mut cosets: Vec<MathSet<T>> = Vec::new();
        for element in group_elements {
            let coset = self.coset(subgroup, element, coset_type)?;
            if !cosets.contains(&coset) {
                cosets.push(coset);
            }
        }
        Some(cosets)
    }
}