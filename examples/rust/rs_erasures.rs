// Toy RS(6,3) over F7. None denotes a known erasure, not corruption.
const P: i32 = 7;
const N: usize = 6;
const K: usize = 3;

fn encode(a: [i32; K]) -> Result<[i32; N], &'static str> {
    if a.iter().any(|x| !(0..P).contains(x)) { return Err("invalid coefficient"); }
    Ok(std::array::from_fn(|i| {
        let x = i as i32;
        a.iter().rev().fold(0, |v, c| (v * x + c) % P)
    }))
}

fn recover(frame: [Option<i32>; N]) -> Result<[i32; N], &'static str> {
    let known: Vec<_> = frame.iter().enumerate().filter_map(|(x,y)| {
        y.map(|v| (x as i32, v))
    }).collect();
    if known.iter().any(|&(_,y)| !(0..P).contains(&y)) { return Err("invalid symbol"); }
    if known.len() < K { return Err("not enough observations"); }
    let out = std::array::from_fn(|x| {
        let mut value = 0;
        for (j, &(xj, yj)) in known[..K].iter().enumerate() {
            let mut term = yj;
            for (i, &(xi, _)) in known[..K].iter().enumerate() {
                if i != j {
                    let inv = (1..P).find(|v| (v * (xj - xi)).rem_euclid(P) == 1).unwrap();
                    term = (term * (x as i32 - xi) * inv).rem_euclid(P);
                }
            }
            value += term;
        }
        value % P
    });
    if known.iter().any(|&(x,y)| out[x as usize] != y) { return Err("inconsistent"); }
    Ok(out)
}

fn main() {
    println!("Encoded: {:?}", encode([3,1,2]).unwrap());
    println!("Recovered: {:?}", recover([Some(3),None,Some(6),None,None,Some(2)]).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_messages_and_erasure_masks() {
        let mut seen = std::collections::BTreeSet::new();
        let mut count = 0;
        for a in 0..P { for b in 0..P { for c in 0..P {
            let word = encode([a,b,c]).unwrap();
            assert!(seen.insert(word));
            for mask in 0u32..1 << N {
                let frame = std::array::from_fn(|i| (mask & (1 << i) != 0).then_some(word[i]));
                if mask.count_ones() as usize >= K {
                    assert_eq!(recover(frame), Ok(word)); count += 1;
                } else { assert!(recover(frame).is_err()); }
            }
        }}}
        assert_eq!(count, 14406);
        let zero = [0; N];
        assert_eq!(seen.iter().filter(|&w| *w != zero).map(|w| w.iter().filter(|&&x| x != 0).count()).min(), Some(4));
    }

    #[test]
    fn wrong_observation_and_limit() {
        assert!(recover([Some(1),Some(0),Some(0),Some(0),None,None]).is_err());
        // Exactly three samples provide no redundant consistency check.
        assert_ne!(recover([Some(1),Some(0),Some(0),None,None,None]).unwrap(), [0;N]);
        assert!(recover([Some(7);N]).is_err());
    }
}
