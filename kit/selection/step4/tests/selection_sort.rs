use se_handson::selection_sort;

#[test]
fn three_elements_get_sorted() {
    let mut input = vec![3, 1, 2];
    selection_sort(&mut input);
    assert_eq!(input, vec![1, 2, 3]);
}
