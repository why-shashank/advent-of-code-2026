use std::{collections::HashSet, fmt, fs, io, str::FromStr};

enum Pattern {
    Literal(u64),
    Multiply(u64),
    Divide(u64),
    Replace { old: u64, new: u64 },
    Octal,
    BackSpace,
}

#[derive(Debug)]
pub struct ParsePatternError(pub String);

impl fmt::Display for ParsePatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid pattern: {}", self.0)
    }
}

impl std::error::Error for ParsePatternError {}

impl FromStr for Pattern {
    type Err = ParsePatternError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| ParsePatternError(format!("missing brackets in '{s}'")))?
            .trim();

        match inner {
            "oct" => Ok(Pattern::Octal),
            "bksp" => Ok(Pattern::BackSpace),
            _ if inner.starts_with('*') => {
                let n = inner[1..]
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| ParsePatternError(format!("bad multiplier in '{s}'")))?;
                Ok(Pattern::Multiply(n))
            }
            _ if inner.starts_with('/') => {
                let n = inner[1..]
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| ParsePatternError(format!("bad divider in '{s}'")))?;
                Ok(Pattern::Divide(n))
            }
            _ if inner.contains("->") => {
                let (old, new) = inner.split_once("->").ok_or_else(|| {
                    ParsePatternError(format!("bad arguments for new and old in '{s}'"))
                })?;
                let old = old
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| ParsePatternError(format!("bad old value in '{s}'")))?;
                let new = new
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| ParsePatternError(format!("bad new value in '{s}'")))?;
                Ok(Pattern::Replace { old, new })
            }
            _ => {
                let n = inner
                    .parse::<u64>()
                    .map_err(|_| ParsePatternError(format!("Bad token in '{s}'")))?;
                Ok(Pattern::Literal(n))
            }
        }
    }
}

fn sum_all_reachable_numbers_in_3(buttons: &Vec<&str>) -> u64 {
    let mut reachable = HashSet::new();
    for i in 0..buttons.len() {
        for j in 0..buttons.len() {
            for k in 0..buttons.len() {
                let p1 = Pattern::from_str(buttons[i]).unwrap();
                let p2 = Pattern::from_str(buttons[j]).unwrap();
                let p3 = Pattern::from_str(buttons[k]).unwrap();
                let s1 = transform(0, p1);
                let s2 = transform(s1, p2);
                let s3 = transform(s2, p3);
                reachable.insert(s1);
                reachable.insert(s2);
                reachable.insert(s3);
            }
        }
    }
    reachable.iter().sum()
}

fn sum_all_reachable_numbers_4_digits(buttons: &Vec<&str>) -> u64 {
    fn recursion(current: u64, buttons: &Vec<&str>, distinct_set: &mut HashSet<u64>) {
        if current >= 10000 {
            return;
        }
        if !distinct_set.insert(current) {
            return;
        }
        for button in buttons {
            let new_state = transform(current, Pattern::from_str(*button).unwrap());
            recursion(new_state, buttons, distinct_set);
        }
    }

    let mut distinct_set = HashSet::new();
    recursion(0, buttons, &mut distinct_set);
    distinct_set.into_iter().sum()
}

fn transform(current_state: u64, current_pattern: Pattern) -> u64 {
    match current_pattern {
        Pattern::Literal(num) => {
            if current_state == 0 {
                num
            } else {
                current_state * 10 + num
            }
        }
        Pattern::Multiply(num) => current_state * num,
        Pattern::Divide(num) => {
            return current_state / num;
        }
        Pattern::Replace { old, new } => {
            let current = current_state.to_string();
            let old = old.to_string();
            let new = new.to_string();
            let replaced = current.replace(&old, new.as_str());
            replaced.parse::<u64>().unwrap()
        }
        Pattern::Octal => {
            let mut result = 0;
            let mut place = 1;
            let mut n = current_state;
            while n > 0 {
                let rem = n % 8;
                result += rem * place;
                n /= 8;
                place *= 10;
            }
            result
        }
        Pattern::BackSpace => current_state / 10,
    }
}

fn main() -> io::Result<()> {
    let input = fs::read_to_string("input.txt")?;
    let buttons: Vec<&str> = input.trim().split_ascii_whitespace().collect();
    println!(
        "Answer to part 1 is {}",
        sum_all_reachable_numbers_in_3(&buttons)
    );
    println!(
        "Answer to part 2 is {}",
        sum_all_reachable_numbers_4_digits(&buttons)
    );
    Ok(())
}
