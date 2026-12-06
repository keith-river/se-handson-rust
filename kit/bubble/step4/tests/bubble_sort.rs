use se_handson::bubble_sort;

#[test]
fn sorted_stays_sorted() {
    let mut input = vec![1, 2, 3, 4, 5];
    bubble_sort(5, &mut input);
    assert_eq!(input, vec![1, 2, 3, 4, 5]);
}
