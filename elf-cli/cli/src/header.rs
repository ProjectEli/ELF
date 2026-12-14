//! 세션 로그 헤더 — YAML front matter 고정 6키 (P022 §3, S044 t12~t20; handoff 삭제 v3.11 S066 t02).
//!
//! 형식: 파일 맨 앞 `---`, 키 6개가 정해진 순서로 한 줄씩, `---`. 날짜와 status는 따옴표 없이,
//! 자유 텍스트(goal, conclusion, user_note)는 항상 작은따옴표(안의 `'`는 `''`), 빈 값 `''`.
//! 파서는 이 모양만 받음(누락, 추가, 순서 어긋남 = 형식 오류, 줄 번호와 기대 키 보고).
//! 예외 = 3.10 이전에 만든 로그의 7키 꼴(goal 다음 줄에 `handoff`): 그대로 읽고, 헤더를 다시 쓸 때 그 줄을
//! 값 그대로 둠(`has_handoff`). 새 로그에는 쓰지 않음.
//! 헤더는 elf 명령만 씀(LogConvention §2) — 렌더는 항상 같은 바이트를 냄.

/// 고정 키 순서(새 로그).
pub const KEYS: [&str; 6] = ["created", "modified", "status", "goal", "conclusion", "user_note"];
/// 3.10 이전 로그에만 있는 키(goal 다음 줄). 읽기만 함.
pub const OLD_HANDOFF: &str = "handoff";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ongoing,
    Complete,
    Deprecated,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Ongoing => "ongoing",
            Status::Complete => "complete",
            Status::Deprecated => "deprecated",
        }
    }
    pub fn parse(s: &str) -> Option<Status> {
        match s {
            "ongoing" => Some(Status::Ongoing),
            "complete" => Some(Status::Complete),
            "deprecated" => Some(Status::Deprecated),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub created: String,
    pub modified: String,
    pub status: Status,
    pub goal: String,
    /// 3.10 이전 로그의 handoff 값(지난 기록). 새 로그는 빈 값
    pub handoff: String,
    /// 헤더에 handoff 줄이 있음(3.10 이전에 만든 로그) — 렌더 때 그 줄을 유지
    pub has_handoff: bool,
    pub conclusion: String,
    pub user_note: String,
}

impl Header {
    pub fn new(date: &str, goal: &str) -> Header {
        Header {
            created: date.to_string(),
            modified: date.to_string(),
            status: Status::Ongoing,
            goal: one_line(goal),
            handoff: String::new(),
            has_handoff: false,
            conclusion: String::new(),
            user_note: String::new(),
        }
    }
}

/// 헤더 형식 오류 — 줄 번호(1부터)와 기대한 것.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderError {
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for HeaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "header line {}: {}", self.line, self.message)
    }
}

/// 값을 한 줄로(줄바꿈 → 공백). 헤더 값은 한 줄 규칙.
pub fn one_line(v: &str) -> String {
    v.replace("\r\n", " ").replace(['\n', '\r'], " ").trim().to_string()
}

/// 자유 텍스트 → `'…'`(안의 `'`는 `''`).
pub fn quote(v: &str) -> String {
    format!("'{}'", one_line(v).replace('\'', "''"))
}

/// `'…'` → 값. 작은따옴표로 감싸지 않았거나 안의 `'`가 짝을 이루지 않으면 Err.
pub fn unquote(raw: &str) -> Result<String, String> {
    let r = raw.trim();
    let inner = r
        .strip_prefix('\'')
        .and_then(|x| x.strip_suffix('\''))
        .ok_or_else(|| format!("expected a single-quoted value, found {r}"))?;
    if inner.replace("''", "").contains('\'') {
        return Err(format!("a ' inside the value must be written '' (found {r})"));
    }
    Ok(inner.replace("''", "'"))
}

/// 헤더 렌더(`---\n` … `---\n`).
pub fn render(h: &Header) -> String {
    let handoff = if h.has_handoff { format!("{OLD_HANDOFF}: {}\n", quote(&h.handoff)) } else { String::new() };
    format!(
        "---\ncreated: {}\nmodified: {}\nstatus: {}\ngoal: {}\n{handoff}conclusion: {}\nuser_note: {}\n---\n",
        h.created,
        h.modified,
        h.status.as_str(),
        quote(&h.goal),
        quote(&h.conclusion),
        quote(&h.user_note)
    )
}

/// 내용 → (헤더, 헤더 뒤 본문의 바이트 위치). 엄격 파싱.
pub fn parse(content: &str) -> Result<(Header, usize), HeaderError> {
    let text = content.strip_prefix('\u{feff}').unwrap_or(content);
    let bom = content.len() - text.len();
    let mut pos = 0usize;
    let mut lines = Vec::new();
    for raw in text.split_inclusive('\n') {
        lines.push((pos, raw));
        pos += raw.len();
        if lines.len() > KEYS.len() + 3 {
            break;
        }
    }
    let line_of = |i: usize| -> &str { lines.get(i).map(|(_, l)| l.trim_end_matches(['\n', '\r'])).unwrap_or("") };
    if line_of(0) != "---" {
        return Err(HeaderError { line: 1, message: "expected '---' (YAML front matter with the 6 header keys)".into() });
    }
    // 3.10 이전 로그 = goal 다음 줄에 handoff(7키). 그 줄이 있으면 읽고 자리를 하나 밀어 나머지를 읽음.
    let has_handoff = line_of(KEYS.len() - 1).starts_with(&format!("{OLD_HANDOFF}:"));
    let order: Vec<&str> = if has_handoff {
        vec![KEYS[0], KEYS[1], KEYS[2], KEYS[3], OLD_HANDOFF, KEYS[4], KEYS[5]]
    } else {
        KEYS.to_vec()
    };
    let mut vals: Vec<String> = Vec::with_capacity(order.len());
    for (k, key) in order.iter().enumerate() {
        let i = k + 1;
        let l = line_of(i);
        let Some(v) = l.strip_prefix(&format!("{key}:")) else {
            return Err(HeaderError {
                line: i + 1,
                message: format!("expected '{key}: …' (keys in fixed order: {})", order.join(", ")),
            });
        };
        vals.push(v.trim().to_string());
    }
    let close = order.len() + 1;
    if line_of(close) != "---" {
        return Err(HeaderError { line: close + 1, message: format!("expected '---' after the {} header keys", order.len()) });
    }
    let body_at = bom + lines.get(close).map(|(p, l)| p + l.len()).unwrap_or(text.len());
    let status = Status::parse(&vals[2]).ok_or_else(|| HeaderError {
        line: 4,
        message: format!("status must be ongoing, complete or deprecated (found {})", vals[2]),
    })?;
    let mut free = Vec::new();
    for (k, key) in order.iter().enumerate().skip(3) {
        free.push(unquote(&vals[k]).map_err(|m| HeaderError { line: k + 2, message: format!("{key}: {m}") })?);
    }
    let mut free = free.into_iter();
    let mut next = || free.next().unwrap_or_default();
    let goal = next();
    let handoff = if has_handoff { next() } else { String::new() };
    let h = Header { created: vals[0].clone(), modified: vals[1].clone(), status, goal, handoff, has_handoff, conclusion: next(), user_note: next() };
    Ok((h, body_at))
}

/// 헤더를 바꾼 전체 내용(본문 그대로).
pub fn replace(content: &str, h: &Header) -> Result<String, HeaderError> {
    let (_, at) = parse(content)?;
    Ok(format!("{}{}", render(h), &content[at..]))
}

/// `--from` 파일의 맨 앞 YAML 블록 → (키와 값 목록, 나머지 본문). 블록이 없으면 빈 목록.
/// 값은 작은따옴표(`''` escape) 또는 따옴표 없는 한 줄. 같은 키가 두 번이면 Err.
pub fn split_block(text: &str) -> Result<(Vec<(String, String)>, String), String> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let mut it = text.lines().skip_while(|l| l.trim().is_empty()).peekable();
    if it.peek().map(|l| l.trim_end()) != Some("---") {
        let body: Vec<&str> = text.lines().collect();
        return Ok((Vec::new(), body.join("\n").trim_matches('\n').to_string()));
    }
    it.next();
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut closed = false;
    for l in it.by_ref() {
        let t = l.trim_end();
        if t == "---" {
            closed = true;
            break;
        }
        if t.trim().is_empty() {
            continue;
        }
        let Some((k, v)) = t.split_once(':') else {
            return Err(format!("YAML block line is not 'key: value': {t}"));
        };
        let k = k.trim().to_string();
        let v = v.trim();
        let val = if v.starts_with('\'') { unquote(v)? } else { v.to_string() };
        if pairs.iter().any(|(x, _)| *x == k) {
            return Err(format!("YAML block key '{k}' appears twice"));
        }
        pairs.push((k, val));
    }
    if !closed {
        return Err("YAML block at the top of the file is not closed with '---'".into());
    }
    let rest: Vec<&str> = it.collect();
    Ok((pairs, rest.join("\n").trim_matches('\n').to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Header {
        Header {
            created: "2026-11-09".into(),
            modified: "2026-11-10".into(),
            status: Status::Ongoing,
            goal: "파장별 SNR 비교".into(),
            handoff: "A 기각; 미완료 = X; 참조 t01".into(),
            has_handoff: true,
            conclusion: String::new(),
            user_note: "it's ok".into(),
        }
    }

    #[test]
    fn render_parse_roundtrip_and_quote_escape() {
        let h = sample();
        let text = format!("{}# S001: 제목\n\n본문\n", render(&h));
        assert!(text.contains("user_note: 'it''s ok'"));
        assert!(text.contains("conclusion: ''"));
        let (p, at) = parse(&text).unwrap();
        assert_eq!(p, h);
        assert_eq!(&text[at..], "# S001: 제목\n\n본문\n");
    }

    #[test]
    fn parse_rejects_missing_reordered_or_bad_values() {
        let good = render(&sample());
        let swapped = good.replace("goal:", "XX:").replace("handoff:", "goal:").replace("XX:", "handoff:");
        let e = parse(&swapped).unwrap_err();
        assert_eq!(e.line, 5);
        assert!(e.message.contains("goal"));
        assert!(parse(&good.replace("status: ongoing", "status: Active")).unwrap_err().message.contains("status"));
        assert!(parse(&good.replace("goal: '파장별 SNR 비교'", "goal: 파장별")).is_err());
        assert!(parse(&good.replace("user_note: 'it''s ok'", "user_note: 'it's ok'")).is_err());
        assert_eq!(parse("# title\n").unwrap_err().line, 1);
        let missing_close = good.replacen("---\n", "", 2).replacen("", "---\n", 1);
        assert!(parse(&missing_close).is_err());
    }

    /// v3.11(S066 t02): 새 로그 = 6키. 7키 로그는 그대로 읽고, 다시 쓸 때 handoff 줄을 값 그대로 둠.
    #[test]
    fn six_keys_for_new_logs_and_old_handoff_line_is_kept() {
        let new = Header::new("2026-12-14", "목표");
        let text = render(&new);
        assert_eq!(text, "---\ncreated: 2026-12-14\nmodified: 2026-12-14\nstatus: ongoing\ngoal: '목표'\nconclusion: ''\nuser_note: ''\n---\n");
        let (p, at) = parse(&text).unwrap();
        assert_eq!((p.clone(), at), (new, text.len()));
        assert!(!p.has_handoff);
        // 7키 로그: 값을 바꾸어 다시 써도 handoff 줄은 그대로
        let old = format!("{}# S001: t\n", render(&sample()));
        let (mut h, _) = parse(&old).unwrap();
        assert!(h.has_handoff);
        h.conclusion = "결론".into();
        let out = replace(&old, &h).unwrap();
        assert!(out.contains("goal: '파장별 SNR 비교'\nhandoff: 'A 기각; 미완료 = X; 참조 t01'\nconclusion: '결론'\n"));
        // 6키 로그에서 키가 빠지거나 순서가 어긋나면 오류(기대 키 목록에 handoff 없음)
        let e = parse(&text.replace("conclusion: ''\n", "")).unwrap_err();
        assert!(e.message.contains("conclusion") && !e.message.contains("handoff"), "{e}");
    }

    #[test]
    fn replace_keeps_body_and_one_line_values() {
        let text = format!("{}# S001: t\nbody\n", render(&sample()));
        let mut h = sample();
        h.status = Status::Complete;
        h.conclusion = "결론\n두 줄".into();
        let out = replace(&text, &h).unwrap();
        assert!(out.contains("status: complete\n"));
        assert!(out.contains("conclusion: '결론 두 줄'\n"));
        assert!(out.ends_with("# S001: t\nbody\n"));
    }

    #[test]
    fn split_block_reads_yaml_and_body() {
        let (kv, body) = split_block("---\nhandoff: '상태 = x; 미완료 = y'\n---\n### 목표 (Goal)\n- a\n").unwrap();
        assert_eq!(kv, vec![("handoff".to_string(), "상태 = x; 미완료 = y".to_string())]);
        assert_eq!(body, "### 목표 (Goal)\n- a");
        let (kv, body) = split_block("\u{feff}### 목표 (Goal)\r\n- a\r\n").unwrap();
        assert!(kv.is_empty());
        assert_eq!(body, "### 목표 (Goal)\n- a");
        assert!(split_block("---\nhandoff: 'x'\n### 목표\n").is_err());
        assert!(split_block("---\na: 1\na: 2\n---\n").is_err());
    }
}
