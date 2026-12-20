//! Password generation from the operating system's CSPRNG. Nothing is stored or logged.

/// Uniform index below `n` (1..=256), by rejection sampling to avoid modulo bias.
fn below(n: usize) -> Result<usize, String> {
    let limit = 256 - 256 % n;
    let mut b = [0u8; 1];
    loop {
        getrandom::fill(&mut b).map_err(|e| e.to_string())?;
        if (b[0] as usize) < limit {
            return Ok(b[0] as usize % n);
        }
    }
}

/// `classes` is [upper, lower, digits, symbols]. Every selected class appears at least once.
pub fn generate(length: usize, classes: [bool; 4], no_ambiguous: bool) -> Result<String, String> {
    const ALL: [&str; 4] = ["ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmnopqrstuvwxyz", "0123456789", "!@#$%^&*()-_=+[]{};:,.?|"];
    let sets: Vec<Vec<char>> = ALL.iter().zip(classes).filter(|(_, on)| *on)
        .map(|(s, _)| s.chars().filter(|c| !no_ambiguous || !"O0Il1|".contains(*c)).collect())
        .collect();
    if sets.is_empty() || !(8..=128).contains(&length) {
        return Err("Choose at least one character type and a length from 8 to 128.".into());
    }
    let pool = sets.concat();
    loop {
        // Redraw the whole password if a class is missing, so no position is favoured.
        let mut out = String::with_capacity(length);
        for _ in 0..length {
            out.push(pool[below(pool.len())?]);
        }
        if sets.iter().all(|s| out.chars().any(|c| s.contains(&c))) {
            return Ok(out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::generate;

    #[test]
    fn honours_length_classes_and_exclusions() {
        for _ in 0..200 {
            let p = generate(12, [true; 4], true).unwrap();
            assert_eq!(p.len(), 12);
            assert!(p.chars().any(|c| c.is_ascii_digit()));
            assert!(!p.chars().any(|c| "O0Il1|".contains(c)));
        }
    }

    #[test]
    fn rejects_bad_options() {
        assert!(generate(16, [false; 4], false).is_err());
        assert!(generate(4, [true; 4], false).is_err());
        assert!(generate(500, [true; 4], false).is_err());
    }
}
