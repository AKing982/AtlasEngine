use crate::cardinality::Cardinality;
use crate::set_type::SetType;

#[derive(Debug, Clone, PartialEq)]
pub struct MathSet<T> {
    collection: SetType<T>
}

impl MathSet<i32> {
    pub fn integers() -> Self {
        Self {
            collection: SetType::Integers
        }
    }

    pub fn integer_range(a: i32, b: i32) -> Self {
        Self {
            collection: SetType::IntegerRange(a..=b)
        }
    }

}

impl<T:PartialEq> MathSet<T> {
    pub fn new(collection: Vec<T>) -> Self {
        let mut unique = Vec::new();
        for element in collection{
            if !unique.contains(&element){
                unique.push(element);
            }
        }
        Self{
            collection: SetType::Finite(unique)
        }
    }

    pub fn cardinality(&self) -> Cardinality {
        match &self.collection {
            SetType::Finite(elements) => {
                Cardinality::Finite(elements.len())
            }
            SetType::Integers => {
                Cardinality::CountablyInfinite
            }
            _ => {
                todo!("Implement cardinality")
            }
        }
    }

    pub fn contains(&self, element: &T) -> bool {
        match &self.collection {
            SetType::Finite(elements) => {
                elements.contains(element)
            }
            _ => {
                false
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        match &self.collection {
            SetType::Finite(elements) => {
                elements.is_empty()
            }
            SetType::Integers => {
                false
            }
            _ => {
                true
            }
        }
    }

    pub fn set_type(&self) -> &SetType<T> {
        &self.collection
    }

    pub fn elements(&self) -> Option<&[T]> {
        match &self.collection {
            SetType::Finite(elements ) => Some(elements.as_slice()),
            SetType::Infinite {..} => None,
            _ => {
                None
            }
        }
    }

    pub fn insert(&mut self, element: T) {
        match &mut self.collection {
            SetType::Finite(elements) => {
                if !elements.contains(&element) {
                    elements.push(element);
                }
            }
            SetType::Infinite { .. } => {
                // Not implemented
            }
            SetType::Integers => {
                // Not implemented
            }
            SetType::IntegerRange(range) => {
                // Not implemented
            }
        }
    }

    pub fn is_subset(&self, other: &Self) -> Option<bool> {
        match (&self.collection, &other.collection) {
            (SetType::Finite(a), SetType::Finite(b)) => {
                Some(a.iter()
                    .all(|x| b.contains(x)))
            }
            (SetType::Finite(a), _) if a.is_empty() => Some(true),
            (SetType::Integers, SetType::Integers) => Some(true),
            (SetType::IntegerRange(_), SetType::Integers) => Some(true),
            (SetType::Integers, SetType::IntegerRange(_)) => Some(false),
            (SetType::IntegerRange(a), SetType::IntegerRange(b)) => {
                Some(a.is_empty() ||
                        (!b.is_empty() &&
                        b.contains(a.start()) &&
                        b.contains(a.end())))
            }
            _ => {
                None
            }
        }
    }
    
    pub fn union(&self, other: &Self) -> Self
    where T: Clone{
        match (&self.collection, &other.collection){
            (SetType::Finite(a), SetType::Finite(b)) => {
                Self::new(
                    a.iter()
                        .chain(b.iter())
                        .cloned()
                        .collect()
                )
            }
            _ => {
                todo!("Union involving infinite sets")
            }
        }
    }

    pub fn intersection(&self, other: &Self) -> Self
    where T: Clone{
        match (&self.collection, &other.collection){
            (SetType::Finite(a), SetType::Finite(b)) => {
                Self::new(
                    a.iter()
                        .filter(|element| b.contains(*element))
                        .cloned()
                        .collect()
                )
            }
            _ => {
                todo!("Intersection involving infinite sets")
            }
        }
    }

    pub fn complement(&self, other: &Self) -> Self
    where T: Clone {
        match (&self.collection, &other.collection){
            (SetType::Finite(a), SetType::Finite(b)) => {
                Self::new(
                    a.iter()
                        .filter(|element| !b.contains(element))
                        .cloned()
                        .collect())
            }
            _ => {
                todo!("Complement involving infinite sets")
            }
        }
    }
    pub fn cartesian_product<U>(&self, other: &MathSet<U>) -> MathSet<(T, U)>
    where
        T: Clone,
        U: Clone + PartialEq,
    {
        match (&self.collection, &other.collection) {
            (SetType::Finite(a), SetType::Finite(b)) => {
                MathSet::new(
                    a.iter()
                        .flat_map(|x| {
                            b.iter()
                                .map(move |y| (x.clone(), y.clone()))
                        })
                        .collect()
                )
            }

            _ => {
                todo!("Cartesian product involving infinite sets")
            }
        }
    }
}