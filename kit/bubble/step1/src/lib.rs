pub fn bubble_sort(n: usize, a: &mut Vec<i32>) {
for i in 0..n {
     for j in 1..n - i {
         if a[j - 1] < a[j] {
             let t = a[j - 1];
             a[j - 1] = a[j];
             a[j] = t;
         }
    }
  }
}
