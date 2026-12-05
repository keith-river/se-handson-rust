use se_handson::merge_sort;

#[test]
fn sorted_stays_sorted() {
    let mut input = vec![1, 2, 3, 4, 5];
    merge_sort(&mut input);
    assert_eq!(input, vec![1, 2, 3, 4, 5]);
}
