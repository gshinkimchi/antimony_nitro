//! Numbers as text. Antimony turns every number into a double and prints it
//! with 15 significant digits, so a number with no more than that can be
//! rewritten digit by digit, without the detour.

/// `printf("%.{prec}g")`
pub fn fmt_g(v: f64, prec: usize) -> String {
    if v.is_nan() {
        return "nan".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "inf".into() } else { "-inf".into() };
    }
    if v == 0.0 {
        return if v.is_sign_negative() { "-0".into() } else { "0".into() };
    }
    let e = format!("{:.*e}", prec - 1, v.abs());
    let (m, x) = e.split_once('e').unwrap();
    let digits: Vec<u8> = m.bytes().filter(|c| *c != b'.').collect();
    let mut out = Vec::new();
    if v < 0.0 {
        out.push(b'-');
    }
    layout(&digits, x.parse().unwrap(), prec as i32, &mut out);
    String::from_utf8(out).unwrap()
}

/// Six digits if that is all there is, and otherwise as many as a double has.
pub fn exact(v: f64) -> String {
    let (brief, full) = (fmt_g(v, 6), fmt_g(v, 15));
    if brief.parse::<f64>() == full.parse::<f64>() { brief } else { full }
}

/// Writes `d.ddd * 10^x` as `%g` does. `digits` starts with a nonzero digit.
fn layout(digits: &[u8], x: i32, prec: i32, out: &mut Vec<u8>) {
    let n = digits.iter().rposition(|c| *c != b'0').unwrap() + 1;
    let d = &digits[..n];
    if x < -4 || x >= prec {
        out.push(d[0]);
        if n > 1 {
            out.push(b'.');
            out.extend_from_slice(&d[1..]);
        }
        out.extend_from_slice(if x < 0 { b"e-" } else { b"e+" });
        let a = x.unsigned_abs();
        if a < 10 {
            out.push(b'0');
        }
        out.extend_from_slice(a.to_string().as_bytes());
    } else if x < 0 {
        out.extend_from_slice(b"0.");
        for _ in 0..(-x - 1) {
            out.push(b'0');
        }
        out.extend_from_slice(d);
    } else {
        let whole = x as usize + 1;
        if n <= whole {
            out.extend_from_slice(d);
            out.resize(out.len() + whole - n, b'0');
        } else {
            out.extend_from_slice(&d[..whole]);
            out.push(b'.');
            out.extend_from_slice(&d[whole..]);
        }
    }
}

/// Rewrites the number `t` (digits, `.`, exponent) as `%.15g` would.
/// None if it is too large or too small.
pub fn canonical(t: &[u8], out: &mut Vec<u8>) -> Option<()> {
    let mut digits = [0u8; 40];
    let mut n = 0;
    let mut long = false;
    let mut x = -1i32;
    let mut seen_dot = false;
    let mut exp = 0i32;
    let mut i = 0;
    while i < t.len() {
        match t[i] {
            b'.' => seen_dot = true,
            b'e' | b'E' => {
                let s = std::str::from_utf8(&t[i + 1..]).unwrap();
                exp = s.parse().ok()?;
                break;
            }
            c => {
                if n > 0 || c != b'0' {
                    if n < digits.len() {
                        digits[n] = c;
                        n += 1;
                    } else {
                        long = true;
                    }
                    if !seen_dot {
                        x += 1;
                    }
                } else if seen_dot {
                    x -= 1;
                }
            }
        }
        i += 1;
    }
    if n == 0 {
        out.push(b'0');
        return Some(());
    }
    let x = x.checked_add(exp)?;
    let sig = digits[..n].iter().rposition(|c| *c != b'0').unwrap() + 1;
    if long || sig > 15 || !(-290..290).contains(&x) {
        let v: f64 = std::str::from_utf8(t).unwrap().parse().ok()?;
        // C++ streams do not read what is too large or too small.
        if v.is_infinite() || v.abs() < 1e-300 {
            return None;
        }
        out.extend_from_slice(fmt_g(v, 15).as_bytes());
        return Some(());
    }
    layout(&digits[..n], x, 15, out);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_matches_the_double_route() {
        let mut seed = 1u64;
        let mut next = |n: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        for _ in 0..200_000 {
            let mut t = String::new();
            for _ in 0..next(18) {
                t.push((b'0' + next(10) as u8 * next(2) as u8) as char);
            }
            if next(2) == 0 || t.is_empty() {
                t.push('.');
                for _ in 0..=next(8) {
                    t.push((b'0' + next(10) as u8 * next(2) as u8) as char);
                }
            }
            if next(3) == 0 {
                t += &format!("e{}", next(60) as i64 - 30);
            }
            let mut out = Vec::new();
            canonical(t.as_bytes(), &mut out).unwrap();
            let want = fmt_g(t.parse().unwrap(), 15);
            assert_eq!(String::from_utf8(out).unwrap(), want, "{t}");
        }
    }

    #[test]
    fn six_digits() {
        assert_eq!(fmt_g(1e-3, 6), "0.001");
        assert_eq!(fmt_g(1234567.0, 6), "1.23457e+06");
        assert_eq!(fmt_g(-2.0, 6), "-2");
    }
}
