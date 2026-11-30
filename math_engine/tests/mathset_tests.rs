#[cfg(test)]
mod tests {
    use math_engine::cardinality::Cardinality;
    use math_engine::mathset::MathSet;
    #[cfg(test)]
    mod tests {
        use math_engine::mathset::MathSet;
        use math_engine::cardinality::Cardinality;

        #[test]
        fn test_set_creation() {
            let set = MathSet::new(vec![1, 2, 3]);

            assert_eq!(set.cardinality(), Cardinality::Finite(3));
        }

        #[test]
        fn test_set_duplicate_elements() {
            let set = MathSet::new(vec![1, 1, 2, 2, 3]);

            assert_eq!(set.cardinality(), Cardinality::Finite(3));
        }

        #[test]
        fn test_set_membership() {
            let set = MathSet::new(vec![1, 2, 3]);

            assert!(set.contains(&2));
            assert!(!set.contains(&4));
        }

        #[test]
        fn test_empty_set() {
            let set = MathSet::<i32>::new(vec![]);

            assert!(set.is_empty());
            assert_eq!(set.cardinality(), Cardinality::Finite(0));
        }

        #[test]
        fn test_intersect_set_a_empty_set_b_non_empty() {
            let set_a = MathSet::<i32>::new(vec![]);
            let set_b = MathSet::new(vec![1, 2, 3]);

            let result = set_a.intersection(&set_b);

            assert!(result.is_empty());
            assert_eq!(result.cardinality(), Cardinality::Finite(0));
        }

        #[test]
        fn test_intersect_sets() {
            let set_a = MathSet::new(vec![1, 2, 3, 4]);
            let set_b = MathSet::new(vec![3, 4, 5, 6]);

            let result = set_a.intersection(&set_b);

            assert_eq!(result.cardinality(), Cardinality::Finite(2));
            assert_eq!(result.elements(), Some(&[3, 4][..]));
        }

        #[test]
        fn test_union_sets() {
            let set_a = MathSet::new(vec![1, 2, 3, 4]);
            let set_b = MathSet::new(vec![5, 6, 7, 8]);

            let result = set_a.union(&set_b);

            assert_eq!(result.cardinality(), Cardinality::Finite(8));
            assert_eq!(
                result.elements(),
                Some(&[1, 2, 3, 4, 5, 6, 7, 8][..])
            );
        }

        #[test]
        fn test_union_set_a_is_empty_set_b_is_nonempty() {
            let set_a = MathSet::new(vec![]);
            let set_b = MathSet::new(vec![4, 5, 6, 7]);

            let result = set_a.union(&set_b);

            assert_eq!(result.cardinality(), Cardinality::Finite(4));
            assert_eq!(result.elements(), Some(&[4, 5, 6, 7][..]));
        }

        #[test]
        fn test_union_set_a_is_non_empty_set_b_empty() {
            let set_a = MathSet::new(vec![4, 5, 6, 7]);
            let set_b = MathSet::new(vec![]);

            let result = set_a.union(&set_b);

            assert_eq!(result.cardinality(), Cardinality::Finite(4));
            assert_eq!(result.elements(), Some(&[4, 5, 6, 7][..]));
        }

        #[test]
        fn test_union_set_a_is_empty_set_b_is_empty() {
            let set_a = MathSet::<i32>::new(vec![]);
            let set_b = MathSet::<i32>::new(vec![]);

            let result = set_a.union(&set_b);

            assert_eq!(result.cardinality(), Cardinality::Finite(0));
            assert_eq!(result.elements(), Some(&[][..]));
            assert!(result.is_empty());
        }

        #[test]
        fn test_complement() {
            let universal = MathSet::new(vec![1, 2, 3, 4, 5, 6]);
            let set_a = MathSet::new(vec![2, 3, 4]);

            let result = universal.complement(&set_a);

            assert_eq!(result.cardinality(), Cardinality::Finite(3));
            assert_eq!(result.elements(), Some(&[1, 5, 6][..]));
        }

        #[test]
        fn test_complement_identical_sets() {
            let set_a = MathSet::new(vec![1, 2, 3]);
            let set_b = MathSet::new(vec![1, 2, 3]);

            let result = set_a.complement(&set_b);

            assert!(result.is_empty());
            assert_eq!(result.cardinality(), Cardinality::Finite(0));
        }

        #[test]
        fn test_cartesian_product() {
            let set_a = MathSet::new(vec![1, 2, 3]);
            let set_b = MathSet::new(vec![4, 5]);

            let result = set_a.cartesian_product(&set_b);

            assert_eq!(result.cardinality(), Cardinality::Finite(6));

            assert_eq!(
                result.elements(),
                Some(&[
                    (1, 4), (1, 5),
                    (2, 4), (2, 5),
                    (3, 4), (3, 5),
                ][..])
            );
        }

        #[test]
        fn test_cartesian_product_empty_set() {
            let set_a = MathSet::<i32>::new(vec![]);
            let set_b = MathSet::new(vec![1, 2, 3]);
            let result = set_a.cartesian_product(&set_b);
            assert!(result.is_empty());
            assert_eq!(result.cardinality(), Cardinality::Finite(0));
        }

        #[test]
        fn test_cartesian_product_self() {
            let set_a = MathSet::new(vec![1, 2]);
            let result = set_a.cartesian_product(&set_a);
            assert_eq!(result.cardinality(), Cardinality::Finite(4));
            assert_eq!(
                result.elements(),
                Some(&[
                    (1, 1), (1, 2),
                    (2, 1), (2, 2),
                ][..])
            );
        }
    }

    #[test]
    fn test_is_subset() {
        let a = MathSet::new(vec![1, 2, 3]);
        let b = MathSet::new(vec![1, 2, 3, 4, 5]);

        assert_eq!(a.is_subset(&b), Some(true));
    }

    #[test]
    fn test_is_not_subset() {
        let a = MathSet::new(vec![9, 7, 6]);
        let b = MathSet::new(vec![1, 2, 3, 4, 5]);

        assert_eq!(a.is_subset(&b), Some(false));
    }

    #[test]
    fn test_empty_set_is_subset() {
        let a = MathSet::<i32>::new(vec![]);
        let b = MathSet::new(vec![1, 2, 3]);

        assert_eq!(a.is_subset(&b), Some(true));
    }

    #[test]
    fn test_set_is_subset_of_itself() {
        let a = MathSet::new(vec![1, 2, 3]);

        assert_eq!(a.is_subset(&a), Some(true));
    }

    #[test]
    fn test_integer_range_subset() {
        let a = MathSet::integer_range(-100, 100);
        let b = MathSet::integer_range(-1000, 1000);

        assert_eq!(a.is_subset(&b), Some(true));
        assert_eq!(b.is_subset(&a), Some(false));
    }

    #[test]
    fn test_integer_range_subset_of_integers() {
        let a = MathSet::integer_range(-100, 100);
        let z = MathSet::integers();

        assert_eq!(a.is_subset(&z), Some(true));
        assert_eq!(z.is_subset(&a), Some(false));
    }

    #[test]
    fn test_finite_empty_set(){
        let a = MathSet::new(vec![]);
        let b = MathSet::integer_range(-100, 100);
        assert_eq!(a.is_subset(&b), Some(true));
    }

    #[test]
    fn test_disjoint_intersection() {
        let set_a = MathSet::new(vec![1, 2, 3]);
        let set_b = MathSet::new(vec![4, 5, 6]);

        let result = set_a.intersection(&set_b);

        assert!(result.is_empty());
        assert_eq!(result.cardinality(), Cardinality::Finite(0));
        assert_eq!(result.elements(), Some(&[][..]));
    }

    #[test]
    fn test_non_disjoint_intersection() {
        let set_a = MathSet::new(vec![1, 2, 3]);
        let set_b = MathSet::new(vec![3, 4, 5]);

        let result = set_a.intersection(&set_b);

        assert!(!result.is_empty());
        assert_eq!(result.cardinality(), Cardinality::Finite(1));
        assert_eq!(result.elements(), Some(&[3][..]));
    }
    
    


}