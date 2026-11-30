#[cfg(test)]
mod tests {
    use math_engine::binaryop::BinaryOp;
    use math_engine::cardinality::Cardinality;
    use math_engine::coset_type::CosetType;
    use math_engine::group::*;
    use math_engine::mathset::MathSet;
    use math_engine::set_type::SetType::Finite;

    #[test]
    fn test_group_modular_multiplication() {
        let group = Group::new(
            MathSet::new(vec![1, 2, 3, 4]),
            BinaryOp::ModularMultiplication(5),
        );

        assert_eq!(group.operate(&2, &3), 1);
        assert_eq!(group.operate(&3, &4), 2);
        assert_eq!(group.operate(&4, &4), 1);
        assert_eq!(group.is_closed(), Some(true));
    }

    #[test]
    fn test_group_integer_addition() {
        let group = Group::new(
            MathSet::integers(),
            BinaryOp::Addition);

        assert_eq!(group.order(), Cardinality::CountablyInfinite);
        assert_eq!(group.operate(&8, &8), 16);
        assert_eq!(group.operate(&-5, &5), 0);
        assert_eq!(group.operate(&-4, &-6), -10);

        assert_eq!(group.is_closed(), None);
        assert_eq!(group.is_associative(), None);
    }

    #[test]
    fn test_group_modular_addition() {
        let group = Group::new(
            MathSet::new(vec![0, 1, 2, 3]),
            BinaryOp::ModularAddition(4),
        );

        assert_eq!(group.order(), Cardinality::Finite(4));
        assert_eq!(group.operate(&1, &2), 3);
        assert_eq!(group.operate(&2, &2), 0);
        assert_eq!(group.operate(&2, &3), 1);
        assert_eq!(group.operate(&3, &3), 2);
        assert_eq!(group.operate(&0, &3), 3);

        assert_eq!(group.is_closed(), Some(true));
        assert_eq!(group.is_associative(), Some(true));
    }

    #[test]
    fn test_group_associative() {
        let group = Group::new(
            MathSet::new(vec![0, 1, 2, 3]),
            BinaryOp::ModularAddition(4),
        );

        assert_eq!(group.is_associative(), Some(true));
    }

    #[test]
    fn test_group_integers_associative(){
        let group = Group::new(
            MathSet::integer_range(-1_000_000, 1_000_000),
            BinaryOp::Addition,
        );
        assert_eq!(group.is_associative(), Some(true));
    }

    #[test]
    fn test_group_integers_multiplication_associative(){
        let group = Group::new(
            MathSet::integer_range(1_000_000, 1_000_000),
            BinaryOp::Multiplication,
        );
        assert_eq!(group.is_associative(), Some(true));
    }

    #[test]
    fn test_additive_identity() {
        let group = Group::new(
            MathSet::new(vec![0, 1, 2, 3]),
            BinaryOp::ModularAddition(4),
        );

        assert_eq!(group.is_identity(&0), Some(true));
        assert_eq!(group.is_identity(&1), Some(false));
        assert_eq!(group.is_identity(&2), Some(false));
    }

    #[test]
    fn test_multiplicative_identity() {
        let group = Group::new(
            MathSet::new(vec![1, 2, 3, 4]),
            BinaryOp::ModularMultiplication(5),
        );

        assert_eq!(group.is_identity(&1), Some(true));
        assert_eq!(group.is_identity(&2), Some(false));
    }

    #[test]
    fn test_additive_inverse() {
        let group = Group::new(
            MathSet::new(vec![0, 1, 2, 3, 4]),
            BinaryOp::ModularAddition(5),
        );

        assert_eq!(group.inverse(&0), Some(0));
        assert_eq!(group.inverse(&1), Some(4));
        assert_eq!(group.inverse(&2), Some(3));
    }

    #[test]
    fn test_cyclic_group_modular_addition() {
        let group = Group::new(
            MathSet::new(vec![0, 1, 2, 3, 4]),
            BinaryOp::ModularAddition(5),
        );

        assert_eq!(group.is_group(), Some(true));
        assert_eq!(group.is_cyclic(), Some(true));
    }

    #[test]
    fn test_abelian_modular_addition() {
        let group = Group::new(
            MathSet::new(vec![0, 1, 2, 3, 4]),
            BinaryOp::ModularAddition(5),
        );

        assert_eq!(group.is_abelian(), Some(true));
    }

    #[test]
    fn test_left_coset() {
        let g = Group::new(
            MathSet::new(vec![0, 1, 2, 3, 4, 5]),
            BinaryOp::ModularAddition(6),
        );

        let h = Group::new(
            MathSet::new(vec![0, 2, 4]),
            BinaryOp::ModularAddition(6),
        );

        let result = g.coset(&h, &1, CosetType::Left).unwrap();
        assert_eq!(result.cardinality(), Cardinality::Finite(3));
        assert_eq!(result.elements(), Some(&[1, 3, 5][..]));
    }

    #[test]
    fn test_subgroup_order() {
        let g = Group::new(
            MathSet::new(vec![0, 1, 2, 3, 4, 5]),
            BinaryOp::ModularAddition(6),
        );

        let h = Group::new(
            MathSet::new(vec![0, 2, 4]),
            BinaryOp::ModularAddition(6),
        );

        assert_eq!(
            g.subgroup_order(&h),
            Some(Cardinality::Finite(3))
        );
    }

    #[test]
    fn test_invalid_subgroup_order() {
        let g = Group::new(
            MathSet::new(vec![0, 1, 2, 3, 4, 5]),
            BinaryOp::ModularAddition(6),
        );

        let h = Group::new(
            MathSet::new(vec![0, 1, 2]),
            BinaryOp::ModularAddition(6),
        );

        assert_eq!(g.subgroup_order(&h), None);
    }

    #[test]
    fn test_subgroup_index() {
        let g = Group::new(
            MathSet::new(vec![0, 1, 2, 3, 4, 5]),
            BinaryOp::ModularAddition(6),
        );

        let h = Group::new(
            MathSet::new(vec![0, 2, 4]),
            BinaryOp::ModularAddition(6),
        );

        assert_eq!(
            g.subgroup_index(&h),
            Some(Cardinality::Finite(2))
        );
    }


}