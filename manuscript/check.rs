// Exact arithmetic for the two orders of multiplication in Theorem 1.
// First 51 terms from OEIS A156834 rev. 20 and A156833 rev. 11.
const A: [i128; 51] = [
    1, 2, 3, 5, 5, 12, 7, 17, 19, 30, 11, 63, 13, 56, 99, 89, 17, 154, 19, 269, 237, 132, 23, 509,
    301, 182, 379, 783, 29, 1230, 31, 881, 813, 306, 2125, 2431, 37, 380, 1299, 4157, 41, 4822, 43,
    3695, 6175, 552, 47, 8529, 5587, 6266, 2787,
];
const B: [i128; 51] = [
    1, 2, 3, 6, 5, 16, 7, 24, 24, 38, 11, 103, 13, 68, 127, 144, 17, 261, 19, 404, 291, 152, 23,
    994, 370, 206, 540, 1093, 29, 2195, 31, 1584, 943, 338, 2543, 4808, 37, 416, 1479, 7371, 41,
    7929, 43, 4691, 8976, 596, 47, 18876, 6510, 11035, 3091,
];
const N: usize = 2048;

fn gcd(mut x: usize, mut y: usize) -> usize {
    while y != 0 {
        (x, y) = (y, x % y);
    }
    x
}

fn factors(mut n: usize) -> (usize, i128) {
    let (mut count, mut mu) = (0, 1);
    for p in 2..=n {
        if p > n {
            break;
        }
        if n % p == 0 {
            n /= p;
            count += 1;
            mu = -mu;
            while n % p == 0 {
                n /= p;
                count += 1;
                mu = 0;
            }
        }
    }
    (count, mu)
}

fn c(d: usize, q: usize) -> i128 {
    let mut b = 1;
    for i in 1..d.min(q) {
        let num = b * (d.max(q) - 1 + i) as i128;
        assert_eq!(num % i as i128, 0);
        b = num / i as i128;
    }
    b
}

// Enumerate tuples with the final entry fixed, independently of inversion.
fn enumerate(d: usize, r: usize, lo: usize, common: usize) -> i128 {
    if d == 1 {
        return i128::from(gcd(common, r) == 1);
    }
    (lo..=r)
        .map(|x| enumerate(d - 1, r, x, gcd(common, x)))
        .sum()
}

fn main() {
    let mut div = vec![vec![]; N + 1];
    for d in 1..=N {
        for n in (d..=N).step_by(d) {
            div[n].push(d);
        }
    }
    let mut a = vec![0_i128; N + 1];
    let mut ti = a.clone();
    let mut s = a.clone();
    let mut phi = a.clone();
    let mut p = vec![Vec::new(); N + 1];
    let mut mu = a.clone();
    let mut omega = vec![0; N + 1];
    for d in 1..=N {
        (omega[d], mu[d]) = factors(d);
        phi[d] = (1..=d).filter(|&x| gcd(x, d) == 1).count() as i128;
        p[d] = vec![0; N / d + 1];
        for q in 1..=N / d {
            let count = c(d, q);
            s[d * q] += count;
            a[d * q] += phi[d] * count;
            ti[d * q] += d as i128 * count;
            let lower: i128 = div[q].iter().filter(|&&r| r < q).map(|&r| p[d][r]).sum();
            p[d][q] = count - lower;
            assert!(p[d][q] >= 0);
            if d <= 10 && q <= 10 {
                assert_eq!(p[d][q], enumerate(d, q, 1, 0));
            }
        }
    }
    let mut tally = [0; 4];
    for n in 1..=N {
        let b: i128 = div[n].iter().map(|&d| mu[n / d] * ti[d]).sum();
        let primitive: i128 = div[n].iter().map(|&d| d as i128 * p[d][n / d]).sum();
        assert_eq!(b, primitive);
        if n <= 51 {
            assert_eq!((a[n], b), (A[n - 1], B[n - 1]));
        }
        let mut gap = 0;
        let mut row = 0;
        for &d in &div[n] {
            for &g in &div[n / d] {
                let r = n / d / g;
                if g > 1 && r > 1 {
                    let delta = p[d * g][r] - p[d][r];
                    assert!(delta >= p[g][r]);
                    assert!(delta >= p[g][r] + ((d - 1) * (g - 1)) as i128);
                    if r == 2 {
                        assert_eq!(delta, p[g][r] + ((d - 1) * (g - 1)) as i128);
                    }
                    assert_eq!(delta == p[g][r], d == 1);
                    gap += phi[d] * delta;
                    row += p[g][r];
                }
            }
        }
        assert_eq!(gap, b - a[n]);
        assert_eq!(row, s[n] - div[n].len() as i128);
        assert!(gap >= row && row >= 0);
        assert_eq!(gap == row, omega[n] <= 2);
        assert_eq!(row == 0, omega[n] <= 1);
        if omega[n] <= 1 {
            assert_eq!((a[n], b), (n as i128, n as i128));
        } else {
            assert!(b > a[n] && a[n] > n as i128);
        }
        tally[omega[n].min(3)] += 1;
        if n == 4 || n == 8 {
            println!(
                "n={n} a={} b={b} S={} tau={} gap={gap} row_excess={row}",
                a[n],
                s[n],
                div[n].len()
            );
        }
    }
    println!("OEIS terms matched per sequence = 51");
    println!("Direct tuple counts matched for 1 <= d,r <= 10");
    println!("All assertions passed for 1 <= n <= {N}");
    println!("Counts by number of prime factors (0, 1, 2, at least 3) = {tally:?}");

    for exponent in 1..=3_u32 {
        let mut h = vec![0_i128; N + 1];
        let mut ah = h.clone();
        let mut tf = h.clone();
        for n in 1..=N {
            h[n] = (n as i128).pow(exponent)
                - div[n].iter().filter(|&&d| d < n).map(|&d| h[d]).sum::<i128>();
            assert!(h[n] >= 1);
            ah[n] = div[n].iter().map(|&d| h[d] * c(d, n / d)).sum();
            tf[n] = div[n].iter().map(|&d| (d as i128).pow(exponent) * c(d, n / d)).sum();
        }
        for n in 1..=N {
            let bh: i128 = div[n].iter().map(|&d| mu[n / d] * tf[d]).sum();
            let baseline = (n as i128).pow(exponent);
            let excess = s[n] - div[n].len() as i128;
            assert!(bh - ah[n] >= excess);
            assert_eq!(bh - ah[n] == excess, omega[n] <= 2);
            assert_eq!(ah[n] == baseline, omega[n] <= 1);
            assert_eq!(bh == baseline, omega[n] <= 1);
        }
    }
    for weights in 0..2 {
        let h: Vec<i128> = (0..=N).map(|d| if d == 1 { 2 } else { 2 + (weights * (d % 5)) as i128 }).collect();
        let f: Vec<i128> = div.iter().map(|ds| ds.iter().map(|&d| h[d]).sum()).collect();
        let ah: Vec<i128> = (0..=N).map(|n| div[n].iter().map(|&d| h[d] * c(d,n/d)).sum()).collect();
        let tf: Vec<i128> = (0..=N).map(|n| div[n].iter().map(|&d| f[d] * c(d,n/d)).sum()).collect();
        for n in 1..=N {
            let bh: i128 = div[n].iter().map(|&d| mu[n/d] * tf[d]).sum();
            let excess = 2 * (s[n] - div[n].len() as i128);
            assert!(bh-ah[n] >= excess);
            assert_eq!(bh-ah[n] == excess, omega[n]<=2);
            assert_eq!(ah[n] == f[n], omega[n]<=1);
            assert_eq!(bh == f[n], omega[n]<=1);
        }
    }
    for n in 1..=N {
        let r: i128 = div[n].iter().map(|&d| s[d]).sum();
        assert_eq!(r == 3, omega[n] == 1);
        let recovered: i128 = div[n].iter().map(|&d| mu[n/d] * div[d].iter().map(|&k| s[k]).sum::<i128>()).sum();
        assert_eq!(recovered,s[n]);
    }
    let expected = [0,1,4,11,28,67,156,359,818,1847,4146,9275];
    for n in 0..=11 {
        let mut choose = 1_i128;
        let mut value = 0_i128;
        for k in 0..=n {
            value += choose * s[k];
            if k < n { choose = choose * (n-k) as i128 / (k+1) as i128; }
        }
        assert_eq!(value,expected[n]);
    }
    for n in 2..=40 {
        let gn: i128 = div[n].iter().map(|&k| phi[k] * c(n,n/k)).sum();
        let base = c(n,n);
        let bound = (n-1) as i128 * 2_i128.pow((n+n/2-2) as u32);
        assert!(0 <= gn-base && gn-base <= bound);
        let diagonal: i128 = div[n].iter().map(|&d| mu[n/d] * c(n,d)).sum();
        assert_eq!(diagonal,p[n][n]);
    }
    for n in 1..=256 {
        let entries: Vec<i128> = (1..=n).map(|j| div[n].iter().filter(|&&k| k>=j).map(|&k| p[k][n/k]).sum()).collect();
        assert_eq!(entries.iter().sum::<i128>(),div[n].iter().map(|&k| k as i128 * p[k][n/k]).sum::<i128>());
        assert_eq!(entries.iter().all(|&x|x==1),omega[n]<=1);
    }
    println!("Stronger padding bound passed; equality checked at final entry 2");
    println!("Power weights s=1,2,3 and constant/nonmonotone weights passed through 2048");
    println!("A156838 divisor transform and prime criterion passed through 2048");
    println!("A343553 error bound passed for 2 <= n <= 40");
    println!("A157019 binomial-transform prefix matched for 0 <= n <= 11");
    println!("A156839 row criterion passed through 256; A332470 diagonal passed through 40");
}
