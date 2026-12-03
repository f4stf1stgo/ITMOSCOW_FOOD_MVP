/// Алгоритм наибольших остатков.
/// Возвращает целые квоты, сумма == total.
pub fn largest_remainder(total: usize, ratios: &[f64]) -> Vec<usize> {
    let sum_ratio: f64 = ratios.iter().sum();
    let normalized: Vec<f64> = ratios.iter().map(|r| r / sum_ratio).collect();

    let mut base: Vec<usize> = normalized.iter()
        .map(|r| (total as f64 * r).floor() as usize)
        .collect();
    let used: usize = base.iter().sum();
    let mut remainders: Vec<(usize, f64)> = normalized.iter()
        .enumerate()
        .map(|(i, r)| (i, (total as f64 * r).fract()))
        .collect();

    remainders.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let mut left = total - used;
    for (idx, _) in remainders {
        if left == 0 { break; }
        base[idx] += 1;
        left -= 1;
    }
    base
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_to_total_45_45_10() {
        for n in 1..200 {
            let q = largest_remainder(n, &[0.45, 0.45, 0.10]);
            assert_eq!(q.iter().sum::<usize>(), n, "total={n}");
        }
    }

    #[test]
    fn sums_to_total_33_33_33() {
        for n in 1..200 {
            let q = largest_remainder(n, &[1.0/3.0, 1.0/3.0, 1.0/3.0]);
            assert_eq!(q.iter().sum::<usize>(), n, "total={n}");
        }
    }
}
