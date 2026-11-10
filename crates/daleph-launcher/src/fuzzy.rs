pub fn fuzzy_score(query: &str, candidate: &str) -> Option<i32> {
    let q = query.trim();
    if q.is_empty() {
        return Some(0);
    }
    let q_chars: Vec<char> = q.chars().flat_map(char::to_lowercase).collect();
    let c_chars: Vec<char> = candidate.chars().collect();
    let c_lower: Vec<char> = c_chars.iter().flat_map(|c| c.to_lowercase()).collect();
    if q_chars.len() > c_lower.len() {
        return None;
    }
    if c_lower == q_chars {
        return Some(10_000);
    }
    if c_lower.starts_with(&q_chars) {
        let len_penalty = (c_lower.len() - q_chars.len()).min(200) as i32;
        return Some(8_000 - len_penalty * 2);
    }
    score_substring(&c_chars, &c_lower, &q_chars)
        .or_else(|| score_subsequence(&c_chars, &c_lower, &q_chars))
}

fn score_substring(c_chars: &[char], c_lower: &[char], q_chars: &[char]) -> Option<i32> {
    let pos = find_subslice(c_lower, q_chars)?;
    let boundary_bonus = if pos == 0 || is_word_boundary(c_chars, pos) {
        1_200
    } else {
        0
    };
    let pos_penalty = (pos as i32).min(200) * 6;
    let len_penalty = (c_lower.len() - q_chars.len()).min(200) as i32;
    Some(5_000 + boundary_bonus - pos_penalty - len_penalty)
}

fn score_subsequence(c_chars: &[char], c_lower: &[char], q_chars: &[char]) -> Option<i32> {
    let mut qi = 0;
    let mut score = 1_000i32;
    let mut prev_match: Option<usize> = None;
    let mut streak = 0i32;

    for (ci, &ch) in c_lower.iter().enumerate() {
        if qi < q_chars.len() && ch == q_chars[qi] {
            score += step_match_score(prev_match, ci, &mut streak);
            if ci == 0 || is_word_boundary(c_chars, ci) {
                score += 220;
            }
            prev_match = Some(ci);
            qi += 1;
        }
    }

    if qi != q_chars.len() {
        return None;
    }
    let len_penalty = c_lower.len().saturating_sub(q_chars.len()).min(200) as i32;
    Some(score - len_penalty)
}

fn step_match_score(prev_match: Option<usize>, ci: usize, streak: &mut i32) -> i32 {
    match prev_match {
        Some(prev) if ci == prev + 1 => {
            *streak += 1;
            180 + *streak * 40
        }
        Some(prev) => {
            *streak = 0;
            let gap = (ci - prev - 1).min(40) as i32;
            -gap * 12
        }
        None => -((ci.min(50) as i32) * 8),
    }
}

fn find_subslice(haystack: &[char], needle: &[char]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn is_word_boundary(chars: &[char], idx: usize) -> bool {
    if idx == 0 {
        return true;
    }
    let prev = chars[idx - 1];
    let curr = chars[idx];
    matches!(prev, ' ' | '-' | '_' | '/' | '.' | ':')
        || (prev.is_lowercase() && curr.is_uppercase())
}

pub fn score_fields(
    query: &str,
    primary: &str,
    secondary: Option<&str>,
    keywords: &[String],
) -> Option<i32> {
    let mut best = fuzzy_score(query, primary);

    if let Some(sec) = secondary {
        if let Some(s) = fuzzy_score(query, sec) {
            let weighted = s - 1_400;
            best = Some(best.map_or(weighted, |b| b.max(weighted)));
        }
    }

    for kw in keywords {
        if let Some(s) = fuzzy_score(query, kw) {
            let weighted = s - 1_100;
            best = Some(best.map_or(weighted, |b| b.max(weighted)));
        }
    }

    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_exact_then_prefix_then_word_boundary_then_fuzzy() {
        let exact = fuzzy_score("firefox", "Firefox").unwrap();
        let prefix = fuzzy_score("fire", "Firefox Developer Edition").unwrap();
        let boundary = fuzzy_score("code", "Visual Studio Code").unwrap();
        let fuzzy = fuzzy_score("vsc", "Visual Studio Code").unwrap();

        assert!(exact > prefix);
        assert!(prefix > boundary);
        assert!(boundary > fuzzy);
        assert!(fuzzy_score("zzz", "Firefox").is_none());
    }
}
