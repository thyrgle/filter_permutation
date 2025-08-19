use std::collections::HashSet;
use indicatif::ProgressBar;
use itertools::Itertools;

fn subsequences(s: &[usize]) -> HashSet<Vec<usize>> {
    if let Some((head, tail)) = s.split_first() {
        let h = subsequences(&tail);
        let mut h_new = HashSet::new();
        for seq in h.iter() {
            let mut v = Vec::new();
            v.push(*head);
            for e in seq.into_iter() {
                v.push(*e);
            }
            h_new.insert(v);
        }
        h_new.extend(h);
        h_new
    } else {
        HashSet::from([vec![]])
    } 
}


fn three_len_subseqs(s: &[usize]) -> HashSet<(usize, usize, usize)> {
    let mut h = HashSet::new();
    for combo in (0..s.len()).combinations(3) {
        h.insert((s[combo[0]], s[combo[1]], s[combo[2]]));
    }
    h
}

fn four_len_subseqs(s: &[usize]) -> HashSet<(usize, usize, usize, usize)> {
    let mut h = HashSet::new();
    for combo in (0..s.len()).combinations(4) {
        h.insert((s[combo[0]], s[combo[1]], s[combo[2]], s[combo[3]]));
    }
    h
}



fn factorial(n: usize) -> u64 {
    if n == 0 {
        1
    } else {
        return (n as u64) * factorial(n - 1);
    }
}


fn sieve_subseq<const N: usize>() -> usize {
    let s1: [usize; N] = core::array::from_fn(|i| i + 1);
    let seqs1 = subsequences(&s1);
    let s_three_len1 = three_len_subseqs(&s1);
    let mut perms = vec![];

    let pb = ProgressBar::new(factorial(N));
    'outer: for s2 in (1..N+1).permutations(N) {
        pb.inc(1);
        let s_three_len2 = three_len_subseqs(&s2);
        for _ in s_three_len1.intersection(&s_three_len2) {
            continue 'outer;
        }
        perms.push(s2);
    }
    pb.finish();
    
    let mut perm_combos = vec![];
    let pb2 = ProgressBar::new(perms.len() as u64);
    for s2 in perms.clone() {
        pb2.inc(1);
        let s_four_len2 = four_len_subseqs(&s2);
        'outer: for s3 in perms.clone() {
            let s_four_len3 = four_len_subseqs(&s3);
            for _ in s_four_len2.intersection(&s_four_len3) {
                continue 'outer;
            }
            perm_combos.push((s2.clone(), s3));
        }
    }
    pb2.finish();
        

    let pb3 = ProgressBar::new(perm_combos.len() as u64);
    let mut best_len = 0;
    let mut cur_len;
    for (s2, s3) in perm_combos.clone() {
        pb3.inc(1);
        let seqs2 = subsequences(&s2);
        let seqs3 = subsequences(&s3);
        let mut seqs = HashSet::new();
        seqs.extend(&seqs1);
        seqs.extend(&seqs2);
        seqs.extend(&seqs3);
        cur_len = seqs.len();
        if cur_len > best_len {
            best_len = cur_len;
        }
    }
    best_len
}

fn main() {
    println!("{}", sieve_subseq::<11>());
}
