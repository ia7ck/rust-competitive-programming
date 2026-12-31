use std::ops::{Bound, RangeBounds};

/// 更新のない列に対する区間クエリを処理する Sparse Table です。
///
/// 二項演算 `op` は結合則を満たし、かつ冪等（`op(x, x) = x`）である必要があります。
/// 例えば、最小値、最大値、ビットごとの論理和に使えます。
///
/// [参考資料: ABC282 F 解説](https://atcoder.jp/contests/abc282/editorial/5403)
///
/// # Examples
///
/// ```
/// use sparse_table::SparseTable;
///
/// let table = SparseTable::new(vec![4, 1, 5, 2, 3], |&x, &y| x.min(y));
/// assert_eq!(table.fold(..), 1);
/// assert_eq!(table.fold(2..4), 2);
/// assert_eq!(table.fold(2..=2), 5);
/// ```
#[derive(Debug, Clone)]
pub struct SparseTable<T, F> {
    // table[k][i] は i から始まる長さ 2^k の区間の積
    table: Vec<Vec<T>>,
    op: F,
}

impl<T, F> SparseTable<T, F>
where
    F: Fn(&T, &T) -> T,
{
    /// 長さ `n` の列から O(n log n) 時間・空間で構築します。
    pub fn new(values: Vec<T>, op: F) -> Self {
        let n = values.len();
        let mut table = vec![values];
        let mut half = 1;
        while half <= n / 2 {
            let prev = table.last().unwrap();
            let next = prev
                .iter()
                .zip(&prev[half..])
                .map(|(x, y)| op(x, y))
                .collect();
            table.push(next);
            half *= 2;
        }
        Self { table, op }
    }

    /// `range` 内の要素を左から順に `op` で畳み込んだ結果を O(1) 時間で返します。
    ///
    /// # Panics
    ///
    /// 区間が空、または列の範囲外の場合に panic します。
    pub fn fold(&self, range: impl RangeBounds<usize>) -> T {
        let n = self.table[0].len();
        let start = match range.start_bound() {
            Bound::Included(&start) => start,
            Bound::Excluded(&start) => start.checked_add(1).expect("range start overflows usize"),
            Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            Bound::Included(&end) => end.checked_add(1).expect("range end overflows usize"),
            Bound::Excluded(&end) => end,
            Bound::Unbounded => n,
        };
        assert!(start < end && end <= n);

        // 両端から長さ 2^k の区間を取る。冪等性により、重なる部分は二度数えてもよい。
        let k = (end - start).ilog2() as usize;
        let row = &self.table[k];
        (self.op)(&row[start], &row[end - (1 << k)])
    }
}

#[cfg(test)]
mod tests {
    use super::SparseTable;
    use std::ops::Bound::{Excluded, Included};

    #[test]
    fn range_minimum() {
        let a = [4, -1, 5, 2, 3, 0, 7, -1, 6];
        let table = SparseTable::new(a.to_vec(), |&x, &y| x.min(y));
        for l in 0..a.len() {
            for r in l + 1..=a.len() {
                assert_eq!(table.fold(l..r), *a[l..r].iter().min().unwrap());
            }
        }
        assert_eq!(table.fold(..=2), -1);
        assert_eq!(table.fold(3..), -1);
        assert_eq!(table.fold((Excluded(1), Included(4))), 2);
    }

    #[test]
    fn non_commutative_operation() {
        let values = (0..7).map(|i| (i, i)).collect();
        let table = SparseTable::new(values, |&(first, _), &(_, last)| (first, last));
        assert_eq!(table.fold(1..6), (1, 5));
    }

    #[test]
    #[should_panic]
    fn empty_range() {
        SparseTable::new(vec![1], |&x, &y| x.min(y)).fold(0..0);
    }

    #[test]
    #[should_panic]
    fn out_of_bounds() {
        SparseTable::new(vec![1], |&x, &y| x.min(y)).fold(..=1);
    }
}
