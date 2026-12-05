pub fn merge_sort(a: &mut Vec<i32>) {
let n = a.len();
if n < 2 {
return;
}
let mid = n / 2;
let mut left = a[..mid].to_vec();
let mut right = a[mid..].to_vec();
merge_sort(&mut left);
merge_sort(&mut right);
merge(a, &left, &right);
}

fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
let n = left.len();
let m = right.len();
let mut i = 0;
let mut j = 0;
let mut k = 0;
while i < n && j < m {
        if left[i] >= right[j] {
            a[k] = left[i];
            i += 1;
        } else {
    a[k] = right[j];
    j += 1;
        }
k += 1;
}
while i < n {
a[k] = left[i];
i += 1;
k += 1;
}
while j < m {
a[k] = right[j];
j += 1;
k += 1;
}
}
