pub fn selection_sort(a: &mut Vec<i32>) {
let n = a.len();
if n < 2 {
return;
}
for i in 0..n - 2 {
let min = find_min(a, i);
if min != i {
let tmp = a[i];
a[i] = a[min];
a[min] = tmp;
}
}
}

fn find_min(a: &Vec<i32>, from: usize) -> usize {
let mut min = from;
for j in from + 1..a.len() {
if a[j] < a[min] {
min = j;
}
}
min
}
