//! `elf log` — 세션 로그 목록과 보기(읽기 전용, P022 §6, S044 t18). 관련 계산 없음.
//!
//! `elf log` = 목록(진행 중 먼저, 이어서 번호 내림차순; 상태와 결론 또는 handoff 한 줄).
//! `elf log show <ID>` = 헤더와 trial 목록(제목, Phase 기록), `elf log show <ID> <tNN>` = 그 trial 본문.

use std::fs;
use std::path::Path;

use crate::header::{self, Header, Status};
use crate::logs::{self, LogFile, Series};
use crate::session::SessionError;
use crate::trial::TrialMeta;

const CELL: usize = 100;

fn cut(s: &str, n: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(n).collect::<String>())
    }
}

fn title_of(body: &str) -> String {
    body.lines().find(|l| l.starts_with("# ")).map(|l| l.trim_start_matches("# ").to_string()).unwrap_or_default()
}

/// 목록 한 줄의 요약: 진행 중 = goal, 그 밖 = conclusion(3.11 전에 폐기한 기록은 사유가 handoff에 있음).
fn summary(h: &Header) -> &str {
    match h.status {
        Status::Ongoing => &h.goal,
        _ if h.conclusion.is_empty() => &h.handoff,
        _ => &h.conclusion,
    }
}

/// 진행 상태 — 도구가 trial에서 계산(v3.11 S066 t02, 헤더 handoff를 대신함).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub trials: usize,
    /// 마지막 trial의 제목 줄(`tNN: 제목`)과 상태(`Phase 1`, `Phase 2`, `deprecated`)
    pub last: Option<(String, &'static str)>,
    /// Phase 2가 없는 trial 번호(폐기한 trial 제외)
    pub pending: Vec<String>,
    /// 마지막으로 Phase 2를 쓴 trial의 번호와 해석 절 첫 줄
    pub last_result: Option<(String, String)>,
}

/// 로그 본문(헤더 뒤) → 진행 상태. Phase 2 = 도구 주석의 phase2 시각 또는 Phase 2 절의 존재(주석 없는 옛 trial).
pub fn progress(body: &str) -> Progress {
    let lines: Vec<&str> = body.split('\n').collect();
    let heads: Vec<usize> = (0..lines.len()).filter(|&i| lines[i].starts_with("## t")).collect();
    let mut p = Progress { trials: heads.len(), ..Default::default() };
    for (k, &i) in heads.iter().enumerate() {
        let end = heads.get(k + 1).copied().unwrap_or(lines.len());
        let title = lines[i].trim_start_matches("## ").trim().to_string();
        let id = title.split(':').next().unwrap_or("").trim().to_string();
        let next = lines.get(i + 1).copied().unwrap_or("");
        let deprecated = next.starts_with(crate::deprecate::MARKER_PREFIX);
        let has_p2 = TrialMeta::parse(next).is_some_and(|m| m.p2.is_some())
            || lines[i + 1..end].iter().filter_map(|l| crate::validate::section_key(l)).any(|k| crate::trial::PHASE2.contains(&k));
        let phase = if deprecated {
            "deprecated"
        } else if has_p2 {
            "Phase 2"
        } else {
            "Phase 1"
        };
        if !deprecated && !has_p2 {
            p.pending.push(id.clone());
        }
        if has_p2 {
            let first = (i + 1..end)
                .find(|&j| crate::validate::section_key(lines[j]) == Some("해석"))
                .and_then(|j| lines[j + 1..end].iter().take_while(|l| !l.starts_with("### ")).map(|l| l.trim()).find(|l| !l.is_empty()));
            if let Some(t) = first {
                p.last_result = Some((id.clone(), t.trim_start_matches("- ").to_string()));
            }
        }
        p.last = Some((title, phase));
    }
    p
}

/// `elf log`: 목록 줄(머리 없이). 이전 형식이면 SessionError::Legacy.
pub fn run_list(root: &Path) -> Result<Vec<String>, SessionError> {
    crate::session::refuse_legacy(root)?;
    let mut rows: Vec<(LogFile, Header, String)> = Vec::new();
    let mut bad = Vec::new();
    for l in logs::scan_all(root) {
        let text = fs::read_to_string(&l.path)?;
        match header::parse(&text) {
            Ok((h, at)) => {
                let t = title_of(&text[at..]);
                rows.push((l, h, t));
            }
            Err(e) => bad.push(format!("{}: header line {}: {} — run `elf check logs`", logs::rel_of(&l), e.line, e.message)),
        }
    }
    rows.sort_by(|a, b| {
        let oa = a.1.status != Status::Ongoing;
        let ob = b.1.status != Status::Ongoing;
        (oa, a.0.series == Series::S, std::cmp::Reverse(a.0.num)).cmp(&(ob, b.0.series == Series::S, std::cmp::Reverse(b.0.num)))
    });
    let mut out: Vec<String> = rows
        .iter()
        .map(|(l, h, t)| {
            let s = summary(h);
            let tail = if s.is_empty() { String::new() } else { format!(" — {}", cut(s, CELL)) };
            format!("{} · {} · {} · {}{tail}", l.id, h.status.as_str(), h.modified, cut(t.split_once(": ").map_or(t.as_str(), |x| x.1), 60))
        })
        .collect();
    out.extend(bad.into_iter().map(|b| format!("warn: {b}")));
    if out.is_empty() {
        out.push("no session logs yet — start one with `elf session new \"<title>\" --goal '<goal>'`".into());
    }
    Ok(out)
}

/// `elf log show <ID> [tNN]`.
pub fn run_show(root: &Path, id: &str, trial: Option<&str>) -> Result<Vec<String>, SessionError> {
    crate::session::refuse_legacy(root)?;
    let log = logs::resolve(root, Some(id))?;
    let (h, text) = logs::read(&log)?;
    let (_, at) = header::parse(&text).map_err(|e| SessionError::BadHeader(e.to_string()))?;
    let body = &text[at..];
    let lines: Vec<&str> = body.split('\n').collect();
    let heads: Vec<usize> = (0..lines.len()).filter(|&i| lines[i].starts_with("## t")).collect();
    if let Some(t) = trial {
        let n: u32 = t.trim_start_matches('t').parse().map_err(|_| SessionError::NotFound(format!("{id} {t}")))?;
        let want = format!("## t{n:02}:");
        let Some(k) = heads.iter().position(|&i| lines[i].starts_with(&want)) else {
            return Err(SessionError::NotFound(format!("{id} t{n:02}")));
        };
        let end = heads.get(k + 1).copied().unwrap_or(lines.len());
        let mut out: Vec<String> = lines[heads[k]..end].iter().map(|s| s.to_string()).collect();
        while out.last().is_some_and(|l| l.trim().is_empty() || l.trim() == "---") {
            out.pop();
        }
        return Ok(out);
    }
    let mut out = vec![
        format!("{} · {}", log.id, title_of(body).split_once(": ").map_or(String::new(), |x| x.1.to_string())),
        format!("path: {}", logs::rel_of(&log)),
        format!("status: {} · created {} · modified {}", h.status.as_str(), h.created, h.modified),
        format!("goal: {}", h.goal),
    ];
    // 3.10 이전 로그의 handoff 줄은 갱신되지 않는 지난 기록(v3.11.1 S069): 현재 상태로 읽히지 않게 표시
    if h.has_handoff && !h.handoff.is_empty() {
        let label = if h.status == Status::Deprecated {
            "handoff (deprecation reason, before 3.11)"
        } else {
            "handoff (before 3.11, not updated; the state is in the trials)"
        };
        out.push(format!("{label}: {}", h.handoff));
    }
    for (k, v) in [("conclusion", &h.conclusion), ("user_note", &h.user_note)] {
        if !v.is_empty() {
            out.push(format!("{k}: {v}"));
        }
    }
    out.push(format!("trials: {}", heads.len()));
    for &i in &heads {
        let title = lines[i].trim_start_matches("## ").trim();
        let meta = lines.get(i + 1).and_then(|l| TrialMeta::parse(l));
        let phase = match &meta {
            Some(m) if m.p2.is_some() => format!(" · Phase 2 ({} Phase 1 write(s))", m.writes),
            Some(m) if m.writes > 0 => format!(" · Phase 1 ({} write(s))", m.writes),
            Some(_) => " · Phase 1 template".to_string(),
            None if lines.get(i + 1).is_some_and(|l| l.starts_with(crate::deprecate::MARKER_PREFIX)) => " · deprecated".to_string(),
            None => String::new(),
        };
        out.push(format!("  {}{phase}", cut(title, 90)));
    }
    out.push(format!("body: `elf log show {} tNN`", log.id));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{SessionNewOptions, run_session_new};

    /// v3.11.1(S069): 3.10 이전 로그(7키)의 handoff 줄은 지난 기록으로 표시. 폐기 세션은 폐기 사유로 표시.
    #[test]
    fn show_labels_the_handoff_of_earlier_logs() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("2_Log")).unwrap();
        for t in ["진행", "폐기"] {
            run_session_new(root, &SessionNewOptions { title: t.into(), date: "2026-11-09".into(), goal: "g".into(), gov: false }).unwrap();
        }
        let seven = |p: &std::path::Path, status: &str, handoff: &str| {
            let c = fs::read_to_string(p).unwrap().replace("status: ongoing", &format!("status: {status}"));
            fs::write(p, c.replace("conclusion: ''", &format!("handoff: '{handoff}'\nconclusion: ''"))).unwrap();
        };
        seven(&root.join("2_Log/S/S001_log.md"), "ongoing", "옛 상태; 미완료 = 발행");
        seven(&root.join("2_Log/S/S002_log.md"), "deprecated", "폐기 S002-D01: 조건 오류");
        let s = run_show(root, "S001", None).unwrap();
        assert!(s.iter().any(|x| x == "handoff (before 3.11, not updated; the state is in the trials): 옛 상태; 미완료 = 발행"), "{s:?}");
        let d = run_show(root, "S002", None).unwrap();
        assert!(d.iter().any(|x| x == "handoff (deprecation reason, before 3.11): 폐기 S002-D01: 조건 오류"), "{d:?}");
    }

    /// v3.11(S066 t02): 진행 상태를 trial에서 읽음 — 도구 주석, 주석 없는 옛 trial(Phase 2 절의 유무), 폐기한 trial.
    #[test]
    fn progress_is_read_from_trials() {
        assert_eq!(progress("# S001: t\n\n<!-- 규범 -->\n"), Progress::default());
        let body = "# S001: t\n\n\
## t01: 첫\n<!-- elf-trial: phase1 a ~ a (2 writes); phase2 b -->\n\n### 목표 (Goal)\n- g\n\n### 해석 (Interpretation)\n\n- 예상 일치 정도: 일치\n- 둘째 줄\n\n### 교훈 (Lessons)\n- l\n\n---\n\n\
## t02: (폐기 S001-D01)\n> **Deprecated**: S001-D01 · 2026-11-09 · t02\n\n---\n\n\
## t03: 옛 형식\n\n### 목표 (Goal)\n- g\n\n### Interpretation\nPrediction match: partial\n\n---\n\n\
## t04: 대기\n<!-- elf-trial: phase1 a ~ a (1 writes) -->\n\n### 목표 (Goal)\n- g\n";
        let p = progress(body);
        assert_eq!(p.trials, 4);
        assert_eq!(p.last, Some(("t04: 대기".to_string(), "Phase 1")));
        assert_eq!(p.pending, vec!["t04".to_string()], "deprecated and finished trials are not pending");
        assert_eq!(p.last_result, Some(("t03".to_string(), "Prediction match: partial".to_string())));
        let first = progress(&body[..body.find("## t02").unwrap()]);
        assert_eq!(first.last_result, Some(("t01".to_string(), "예상 일치 정도: 일치".to_string())));
        assert_eq!((first.last, first.pending.len()), (Some(("t01: 첫".to_string(), "Phase 2")), 0));
    }

    #[test]
    fn list_orders_ongoing_first_and_show_lists_trials() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("2_Log")).unwrap();
        for (t, gov) in [("첫", false), ("둘", false), ("규칙", true)] {
            run_session_new(root, &SessionNewOptions { title: t.into(), date: "2026-11-09".into(), goal: format!("{t} 목표"), gov }).unwrap();
        }
        let p = root.join("2_Log/S/S001_log.md");
        let c = fs::read_to_string(&p).unwrap().replace("status: ongoing", "status: complete").replace("conclusion: ''", "conclusion: '결론 1'");
        fs::write(&p, format!("{c}\n## t01: 시도\n<!-- elf-trial: phase1 2026-11-09T10:00:00+09:00 ~ 2026-11-09T10:00:00+09:00 (1 writes); phase2 2026-11-09T11:00:00+09:00 -->\n\n### 목표 (Goal)\n- x\n\n---\n\n## t02: (폐기 S001-D01)\n> **Deprecated**: S001-D01 · 2026-11-09 · t02\n")).unwrap();
        let l = run_list(root).unwrap();
        assert!(l[0].starts_with("G001 · ongoing") && l[1].starts_with("S002 · ongoing") && l[2].starts_with("S001 · complete"), "{l:?}");
        assert!(l[2].ends_with("— 결론 1"), "{l:?}");
        let s = run_show(root, "S001", None).unwrap();
        assert!(s.iter().any(|x| x == "trials: 2"), "{s:?}");
        assert!(s.iter().any(|x| x == "  t01: 시도 · Phase 2 (1 Phase 1 write(s))"), "{s:?}");
        assert!(s.iter().any(|x| x == "  t02: (폐기 S001-D01) · deprecated"), "{s:?}");
        // 6키 로그(새 세션)는 handoff 줄 없음
        assert!(!s.iter().any(|x| x.starts_with("handoff")), "{s:?}");
        let t = run_show(root, "S001", Some("t1")).unwrap();
        assert_eq!(t.first().map(String::as_str), Some("## t01: 시도"));
        assert_eq!(t.last().map(String::as_str), Some("- x"));
        assert!(matches!(run_show(root, "S001", Some("t09")), Err(SessionError::NotFound(_))));
    }
}
