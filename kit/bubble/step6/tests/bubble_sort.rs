use se_handson::bubble_sort;

#[test]
fn sorted_stays_sorted() {
    let mut input = vec![1, 2, 3, 4, 5];
    bubble_sort(5, &mut input);
    assert_eq!(input, vec![1, 2, 3, 4, 5]);
}

#[test]
fn reversed_becomes_sorted() {
    let mut input = vec![5, 4, 3, 2, 1];
    bubble_sort(5, &mut input);
    assert_eq!(input, vec![1, 2, 3, 4, 5]);
}

#[test]
fn mixed_with_negatives_and_duplicates() {
    let mut input = vec![3, -1, 2, 3, 0, -1];
    bubble_sort(6, &mut input);
    assert_eq!(input, vec![-1, -1, 0, 2, 3, 3]);
}

#[test]
fn one_element() {
    let mut input = vec![42];
    bubble_sort(1, &mut input);
    assert_eq!(input, vec![42]);
}

#[test]
fn empty() {
    let mut input: Vec<i32> = vec![];
    bubble_sort(0, &mut input);
    assert_eq!(input, vec![]);
}
