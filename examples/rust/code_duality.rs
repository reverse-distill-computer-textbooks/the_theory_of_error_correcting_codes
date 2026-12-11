// Small-code laboratory: predict dual weights without enumerating the dual.
fn dual_weights(n: usize, basis: &[u32]) -> Result<Vec<u32>, &'static str> {
    if n > 12 || basis.iter().any(|&w| w >= 1 << n) {
        return Err("use 0..12 coordinates and rows that fit");
    }
    let mut words: Vec<u32> = vec![0];
    for &row in basis {
        if words.contains(&row) {
            return Err("generator rows must be independent");
        }
        words.extend(words.clone().into_iter().map(|w| w ^ row));
    }
    let mut totals = vec![0i64; n + 1];
    for &w in &words {
        let mut p = vec![0i64; n + 1];
        p[0] = 1;
        for i in 0..n {
            let sign = if i < w.count_ones() as usize { -1 } else { 1 };
            for k in (1..=i + 1).rev() {
                p[k] += sign * p[k - 1];
            }
        }
        for (a, b) in totals.iter_mut().zip(p) {
            *a += b;
        }
    }
    Ok(totals.into_iter().map(|t| {
        assert!(t >= 0 && t % words.len() as i64 == 0);
        (t / words.len() as i64) as u32
    }).collect())
}

fn main() {
    println!("Dual of length-7 repetition: {:?}", dual_weights(7, &[127]).unwrap());
    println!("Dual of disjoint parity pairs: {:?}", dual_weights(4, &[3, 12]).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn oracle(n: usize, basis: &[u32]) -> Vec<u32> {
        let mut counts = vec![0; n + 1];
        for x in 0u32..1 << n {
            if basis.iter().all(|b| (x & b).count_ones() % 2 == 0) {
                counts[x.count_ones() as usize] += 1;
            }
        }
        counts
    }

    #[test]
    fn finite_exhaustive() {
        let mut total = 0;
        for n in 1..=6 {
            for a in 1..1 << n {
                for b in a + 1..1 << n {
                    let rows = [a, b];
                    let out = dual_weights(n, &rows).unwrap();
                    assert_eq!(out, oracle(n, &rows));
                    assert_eq!(out.iter().sum::<u32>(), 1 << (n - 2));
                    total += 1;
                }
            }
        }
        assert_eq!(total, 2547);
    }

    #[test]
    fn edges_and_basis_changes() {
        assert_eq!(dual_weights(0, &[]), Ok(vec![1]));
        assert_eq!(dual_weights(7, &[127]), Ok(vec![1,0,21,0,35,0,7,0]));
        assert_eq!(dual_weights(4, &[3, 12]), dual_weights(4, &[3, 15]));
        assert!(dual_weights(4, &[3, 12, 15]).is_err());
        assert!(dual_weights(3, &[8]).is_err());
        assert!(dual_weights(13, &[]).is_err());
    }
}
