// problem: https://judge.yosupo.jp/problem/staticrmq
use proconio::{fastout, input};
use sparse_table::SparseTable;

#[fastout]
fn main() {
    input! {
        n: usize,
        q: usize,
        a: [u32; n],
    }
    let table = SparseTable::new(a, |&x, &y| x.min(y));
    for _ in 0..q {
        input! {
            l: usize,
            r: usize,
        }
        println!("{}", table.fold(l..r));
    }
}
