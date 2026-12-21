use fory_evaluation::nearest_rank;

#[test]
fn nearest_rank_uses_the_approved_contract_for_even_samples() {
    let values = [10, 20, 30, 40].into_iter();
    assert_eq!(nearest_rank(values.clone(), 50), Some(20));
    assert_eq!(nearest_rank(values, 95), Some(40));
}

#[test]
fn nearest_rank_rejects_empty_and_invalid_percentiles() {
    assert_eq!(nearest_rank(std::iter::empty::<u128>(), 50), None);
    assert_eq!(nearest_rank([1, 2, 3], 0), None);
    assert_eq!(nearest_rank([1, 2, 3], 101), None);
}
