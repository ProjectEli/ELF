//! autoread: `elf autoread` — 컨텍스트 재구성 후 거버넌스 digest 재주입 (S031).
//! 불변식 검증 중심: 기본 켬(config 부재=on), 비파괴 병합(타 설정 보존, malformed refuse) ,
//! 마커 수명주기(session_id 단위, 1회 주입, TTL gc), digest 정본 추출(AGENTS 절, 활성 상한, 절단) ,
//! 훅 fail-open(disabled 침묵), update 훅 보장.

use elf_cli::autoread;
use elf_cli::init::{run_init, InitOptions};
use elf_cli::update::{run_update, UpdateOptions};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

fn new_project(tmp: &Path) -> PathBuf {
    run_init(
        tmp,
        &InitOptions {
            name: "P".into(),
            preset: "minimal".into(),
            modules: None,
            categories: vec![],
            lang: "ko-KR".into(),
            date: "2026-07-16".into(),
        },
    )
    .expect("init")
}

fn settings_path(root: &Path) -> PathBuf {
    root.join(".claude").join("settings.json")
}

/// 진행 중 세션 로그를 직접 배치 (YAML 헤더 — header.rs 형식). `text` = goal, t01 제목, t01 해석 첫 줄
/// (v3.11 S066 t02: autoread는 헤더 handoff 대신 trial에서 읽은 상태를 보여 줌).
fn write_active_log(root: &Path, num: u32, text: &str) {
    let id = format!("S{num:03}");
    let h = elf_cli::header::Header::new("2026-07-16", text);
    let content = format!(
        "{}# {id}: test session {num}\n\n## t01: {text}\n<!-- elf-trial: phase1 2026-07-16T10:00:00+09:00 ~ 2026-07-16T10:00:00+09:00 (1 writes); phase2 2026-07-16T11:00:00+09:00 -->\n\n### 목표 (Goal)\n- g\n\n### 해석 (Interpretation)\n- {text}\n\n---\n\n## t02: 다음\n<!-- elf-trial: phase1 2026-07-16T12:00:00+09:00 ~ 2026-07-16T12:00:00+09:00 (1 writes) -->\n\n### 목표 (Goal)\n- g\n",
        elf_cli::header::render(&h)
    );
    fs::create_dir_all(root.join("2_Log/S")).unwrap();
    fs::write(root.join("2_Log/S").join(format!("{id}_log.md")), content).expect("write log");
}

fn session_start_stdin(session_id: &str, source: &str) -> String {
    format!(r#"{{"session_id":"{session_id}","hook_event_name":"SessionStart","source":"{source}"}}"#)
}

fn prompt_stdin(session_id: &str) -> String {
    format!(r#"{{"session_id":"{session_id}","hook_event_name":"UserPromptSubmit","prompt":"go"}}"#)
}

// ── config 극성 (기본 켬) ─────────────────────────────────────────────────────

#[test]
fn config_absent_means_enabled_and_toggle_roundtrip() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    // init은 config에 autoread 키를 쓰지 않음 — 부재 = 켬 (default-on)
    let cfg = fs::read_to_string(root.join(".elf/config.json")).unwrap();
    assert!(!cfg.contains("autoread"));
    assert!(autoread::is_enabled(&root));

    // turn off → .elf에 false 기록, turn on → true 기록 (프로젝트 단위 스위치)
    autoread::run_disable(&root).unwrap();
    assert!(!autoread::is_enabled(&root));
    assert!(fs::read_to_string(root.join(".elf/config.json")).unwrap().contains("\"autoread\": false"));
    autoread::run_enable(&root).unwrap();
    assert!(autoread::is_enabled(&root));
    assert!(fs::read_to_string(root.join(".elf/config.json")).unwrap().contains("\"autoread\": true"));
}

// ── settings.json 병합 (비파괴) ───────────────────────────────────────────────

#[test]
fn init_installs_hooks_and_install_is_idempotent() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    // init이 훅을 배치 (기본 켬의 설치 지점)
    let text = fs::read_to_string(settings_path(&root)).unwrap();
    assert!(text.contains("elf autoread hook session-start"));
    assert!(text.contains("elf autoread hook prompt"));
    assert!(text.contains("startup|compact|resume|clear"));
    for (_, installed) in autoread::hook_states(&root) {
        assert!(installed);
    }
    // 멱등: 재실행 = 무변경
    assert!(!autoread::install_hooks(&root).unwrap());
    assert_eq!(text, fs::read_to_string(settings_path(&root)).unwrap());
}

#[test]
fn install_preserves_foreign_settings_and_hooks() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    // 사용자 설정 + 타 훅이 이미 존재
    fs::write(
        settings_path(&root),
        r#"{
  "permissions": { "allow": ["Bash(ls:*)"] },
  "hooks": {
    "SessionStart": [
      { "matcher": "startup", "hooks": [{ "type": "command", "command": "echo hello" }] }
    ]
  }
}"#,
    )
    .unwrap();
    assert!(autoread::install_hooks(&root).unwrap());
    let v: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(settings_path(&root)).unwrap()).unwrap();
    // 사용자 키, 타 훅 보존
    assert_eq!(v["permissions"]["allow"][0], "Bash(ls:*)");
    let ss = v["hooks"]["SessionStart"].as_array().unwrap();
    assert_eq!(ss.len(), 2, "foreign entry kept + elf entry added");
    assert!(ss.iter().any(|e| e["hooks"][0]["command"] == "echo hello"));
    // elf 항목 재실행 시 중복 증식 없음
    autoread::install_hooks(&root).ok();
    let v2: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(settings_path(&root)).unwrap()).unwrap();
    assert_eq!(v2["hooks"]["SessionStart"].as_array().unwrap().len(), 2);
}

#[test]
fn install_refuses_malformed_settings_without_touching_file() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    fs::write(settings_path(&root), "{ not json").unwrap();
    let err = autoread::install_hooks(&root).unwrap_err();
    assert!(matches!(err, autoread::AutoreadError::Refuse(_)));
    assert_eq!(fs::read_to_string(settings_path(&root)).unwrap(), "{ not json");
}

// ── 마커 수명주기, 훅 진입점 ─────────────────────────────────────────────────

#[test]
fn session_start_marks_and_prompt_injects_exactly_once() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    write_active_log(&root, 2, "state; 미완료 = X; 참조 t01");
    // 3.6부터 CLAUDE.md를 배포하지 않음 — 사용자가 둔 CLAUDE.md가 import하는 경우를 만듦
    fs::write(root.join("CLAUDE.md"), "@AGENTS.md\n").unwrap();

    // compact 감지 → 마커 (stdout 없음 — #15174 우회: 기록만)
    assert!(autoread::run_hook(&root, "session-start", &session_start_stdin("sid-1", "compact")).is_none());
    // 다음 프롬프트 → digest 주입 1회
    let digest = autoread::run_hook(&root, "prompt", &prompt_stdin("sid-1")).expect("digest");
    assert!(digest.contains("context was reconstructed (compact)"));
    // CLAUDE.md `@AGENTS.md` import 유효 → Claude Code가 AGENTS.md를 다시 읽으므로 상시 의무는 1줄 안내 (S043)
    assert!(digest.contains("standing duties not repeated here"), "{digest}");
    assert!(!digest.contains("시작과 컨텍스트 재구성"));
    assert!(digest.contains("S002")); // 활성 세션 Handoff
    assert!(digest.contains("check logs:")); // 카운트
    // 두 번째 프롬프트 = 침묵 (마커 소모됨)
    assert!(autoread::run_hook(&root, "prompt", &prompt_stdin("sid-1")).is_none());
}

#[test]
fn digest_keeps_standing_duties_when_agents_md_is_not_imported() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    let full = |d: &str| d.contains("AGENTS.md standing duties (canonical digest)") && d.contains("시작과 컨텍스트 재구성");
    // 다른 하네스, 사람 터미널(세션 ID 없음) = 블록 유지
    assert!(full(&autoread::run_manual_for(&root, None)));
    // CLAUDE.md 없음(3.6 기본) → 블록 유지(오래된 Claude Code에서도 규칙이 실림)
    assert!(full(&autoread::run_manual_for(&root, Some("sid"))));
    // Claude Code + 유효 import(사용자가 둔 CLAUDE.md) = 1줄 안내
    fs::write(root.join("CLAUDE.md"), "@AGENTS.md\n").unwrap();
    assert!(!full(&autoread::run_manual_for(&root, Some("sid"))));
    // 백틱 안에만 있으면 import되지 않음(Mastication S263 t07 실측) → 블록 유지
    fs::write(root.join("CLAUDE.md"), "규칙: `@AGENTS.md`\n").unwrap();
    assert!(full(&autoread::build_digest_for(&root, "compact", true)));
    // CLAUDE.md 없음 → 블록 유지
    fs::remove_file(root.join("CLAUDE.md")).unwrap();
    assert!(full(&autoread::build_digest_for(&root, "compact", true)));
}

#[test]
fn markers_are_per_session_no_cross_fire() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    autoread::run_hook(&root, "session-start", &session_start_stdin("agent-A", "compact"));
    // 다른 세션(agent-B)의 프롬프트에는 미발동 (멀티에이전트 교차 오발동 방지 — S030 정합)
    assert!(autoread::run_hook(&root, "prompt", &prompt_stdin("agent-B")).is_none());
    // 본인(agent-A)에는 발동
    assert!(autoread::run_hook(&root, "prompt", &prompt_stdin("agent-A")).is_some());
}

#[test]
fn startup_injects_session_start_digest_and_disabled_stays_silent() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    // startup = 새 세션 — LogConvention §0 핵심 요약과 진행 중 Handoff를 첫 프롬프트에 받음(S044 t29)
    autoread::run_hook(&root, "session-start", &session_start_stdin("s", "startup"));
    let b = autoread::pending_banner_for(&root, Some("s")).expect("banner");
    assert!(b.contains("new session") && !b.contains("reconstructed"), "{b}");
    let d = autoread::run_hook(&root, "prompt", &prompt_stdin("s")).expect("startup digest");
    assert!(d.contains("session start") && !d.contains("context was reconstructed"), "{d}");
    assert!(d.contains("LogConvention §0 core summary"), "{d}");
    assert!(autoread::run_hook(&root, "prompt", &prompt_stdin("s")).is_none());
    // disabled → 훅 전체 no-op (훅 잔존, config 게이트)
    autoread::run_disable(&root).unwrap();
    autoread::run_hook(&root, "session-start", &session_start_stdin("s2", "compact"));
    assert!(autoread::run_hook(&root, "prompt", &prompt_stdin("s2")).is_none());
    autoread::run_hook(&root, "session-start", &session_start_stdin("s3", "startup"));
    assert!(autoread::run_hook(&root, "prompt", &prompt_stdin("s3")).is_none());
}

#[test]
fn stale_and_unreadable_markers_are_gced() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    let dir = root.join(autoread::RUNTIME_DIR);
    fs::create_dir_all(&dir).unwrap();
    // TTL(24h) 초과 마커 + 판독 불가 마커
    fs::write(dir.join("old-session"), r#"{"source":"compact","ts":1}"#).unwrap();
    fs::write(dir.join("garbage"), "not json").unwrap();
    // 아무 훅 호출이 부수 gc 수행
    autoread::run_hook(&root, "session-start", &session_start_stdin("fresh", "compact"));
    assert!(!dir.join("old-session").exists());
    assert!(!dir.join("garbage").exists());
    assert!(autoread::run_hook(&root, "prompt", &prompt_stdin("old-session")).is_none());
}

// ── digest 구성 (정본 추출, 상한, 절단) ─────────────────────────────────────────

#[test]
fn digest_caps_active_sessions_and_truncates_handoff() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    let long_handoff = "가".repeat(300);
    for n in 2..=8 {
        write_active_log(&root, n, &long_handoff);
    }
    let d = autoread::build_digest(&root, "manual");
    // 최근(번호 큰 순) 5개 + "+N more" (실측 근거: 활성 27개 프로젝트 — S031 t01)
    for shown in ["S008", "S007", "S006", "S005", "S004"] {
        assert!(d.contains(shown), "missing {shown}");
    }
    assert!(!d.contains("S003 goal:"));
    assert!(d.contains("more active"));
    // 세션당 3줄: goal(120자), trial 수와 Phase 2 없는 trial, 마지막 trial(제목, Phase), 마지막 해석 첫 줄(160자)
    assert!(d.contains(&format!("S008 goal: {}…\n", "가".repeat(120))), "{d}");
    assert!(d.contains("  trials 2 (without Phase 2: t02); last t02: 다음 · Phase 1\n"), "{d}");
    assert!(d.contains(&format!("  last result (t01): {}…\n", "가".repeat(160))), "{d}");
    assert!(!d.contains(&"가".repeat(161)));
    assert!(d.contains("state read from the trials"));
}

// ── fulltext (config 선언식 전문 주입 — ContextReanchor 개정판, S031 t16) ──────

/// config에 `autoread_fulltext` 배열 기록 (스위치 bool과 별도 키 — 기존 config 병합).
fn declare_fulltext(root: &Path, paths: &[&str]) {
    let p = root.join(".elf/config.json");
    let mut v: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&p).unwrap_or_else(|_| "{}".into())).unwrap();
    v["autoread_fulltext"] = serde_json::json!(paths);
    fs::write(&p, serde_json::to_string_pretty(&v).unwrap()).unwrap();
}

#[test]
fn fulltext_declared_files_injected_in_full_with_imperative_footer() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    // 미선언 = digest만 + 명령형 전문 재독 지시 (경로 특정은 프로젝트 라우팅 소관)
    let d0 = autoread::build_digest(&root, "manual");
    assert!(!d0.contains("--- full text:"));
    assert!(d0.contains("before your first substantive action"));
    assert!(d0.contains("Read in full the task-relevant canonical rule documents"));

    fs::create_dir_all(root.join("0_Meta")).ok();
    fs::write(root.join("0_Meta/LocalRule.md"), "# LocalRule\n\nfigure embed 3단 규칙 본문").unwrap();
    declare_fulltext(&root, &["0_Meta/LocalRule.md"]);
    let d = autoread::build_digest(&root, "compact");
    // 전문 블록 + 출처 표기 + 명령형 적용 지시(fulltext 분기)
    assert!(d.contains("--- full text: 0_Meta/LocalRule.md"));
    assert!(d.contains("figure embed 3단 규칙 본문"));
    assert!(d.contains("declared canonical rules is included above"));
    assert!(d.contains("do not act on the compact summary alone"));
}

#[test]
fn fulltext_unsafe_and_missing_paths_fail_open() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    declare_fulltext(&root, &["../outside.md", "0_Meta/absent.md"]);
    // 트리 이탈, 부재 — digest는 정상 생성(fail-open), 각 1행 표기, 전문 블록 없음
    let d = autoread::build_digest(&root, "compact");
    assert!(d.contains("path escapes the project tree: ../outside.md"));
    assert!(d.contains("declared but unreadable: 0_Meta/absent.md"));
    assert!(!d.contains("--- full text:"));
    // 훅 경로도 동일 (주입 자체는 성공)
    autoread::run_hook(&root, "session-start", &session_start_stdin("s", "compact"));
    assert!(autoread::run_hook(&root, "prompt", &prompt_stdin("s")).is_some());
    // status가 선언 상태 표면화
    let st = autoread::run_status(&root).unwrap();
    let joined = st.lines.join("\n");
    assert!(joined.contains("../outside.md — UNSAFE PATH"));
    assert!(joined.contains("0_Meta/absent.md — MISSING"));
}

#[test]
fn fulltext_declaration_survives_toggle_roundtrip() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    declare_fulltext(&root, &["0_Meta/LocalRule.md"]);
    // disable/enable이 스위치 bool만 조작 — 선언 목록 비파괴 (별도 키 설계 근거)
    autoread::run_disable(&root).unwrap();
    autoread::run_enable(&root).unwrap();
    assert_eq!(autoread::fulltext_list(&root), vec!["0_Meta/LocalRule.md".to_string()]);
}

// ── 배너 (보조 주입 채널) ─────────────────────────────────────────────────────

/// 수동 digest(인수 없는 `elf autoread`)가 대기 마커를 해제 — 구 `ack` 기능 흡수(v2.26).
/// 세션 ID가 없으면(사람이 연 터미널, 다른 하네스) 세션 구분 없이 동작.
#[test]
fn banner_pending_then_cleared_by_manual_digest_without_session_id() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    assert!(autoread::pending_banner_for(&root, None).is_none());
    autoread::run_hook(&root, "session-start", &session_start_stdin("s", "resume"));
    let b = autoread::pending_banner_for(&root, None).expect("banner");
    assert!(b.contains("elf autoread"));
    let d = autoread::run_manual_for(&root, None);
    assert!(d.contains("context was reconstructed (manual)"), "{d}");
    assert!(d.contains("marker(s) cleared: 1"), "{d}");
    assert!(autoread::pending_banner_for(&root, None).is_none());
    // 마커가 없으면 해제 줄 없음
    assert!(!autoread::run_manual_for(&root, None).contains("cleared"));
}

/// 세션 ID가 있으면 배너와 해제가 그 세션에 한정 — 다른 세션의 대기 주입을 건드리지 않음(v2.26).
#[test]
fn banner_and_manual_clear_are_scoped_to_the_session() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    autoread::run_hook(&root, "session-start", &session_start_stdin("sid-a", "compact"));
    // 다른 세션 B: 배너 없음, 수동 digest가 A의 마커를 지우지 않음
    assert!(autoread::pending_banner_for(&root, Some("sid-b")).is_none());
    assert!(!autoread::run_manual_for(&root, Some("sid-b")).contains("cleared"));
    assert!(autoread::pending_banner_for(&root, Some("sid-a")).is_some());
    // A의 다음 프롬프트는 여전히 digest 주입
    assert!(autoread::run_hook(&root, "prompt", &prompt_stdin("sid-a")).is_some());
    // A가 수동으로 받은 경우: 자기 마커만 해제
    autoread::run_hook(&root, "session-start", &session_start_stdin("sid-a", "compact"));
    autoread::run_hook(&root, "session-start", &session_start_stdin("sid-c", "compact"));
    assert!(autoread::run_manual_for(&root, Some("sid-a")).contains("marker(s) cleared: 1"));
    assert!(autoread::pending_banner_for(&root, Some("sid-a")).is_none());
    assert!(autoread::pending_banner_for(&root, Some("sid-c")).is_some());
}

/// e2e: 환경 변수 `CLAUDE_CODE_SESSION_ID`로 세션 판정(하네스가 Bash, 훅에 설정하는 값).
#[test]
fn e2e_banner_uses_claude_code_session_id_env() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    autoread::run_hook(&root, "session-start", &session_start_stdin("sid-a", "compact"));
    let run = |sid: Option<&str>| -> String {
        let mut c = assert_cmd::Command::cargo_bin("elf").unwrap();
        c.env("ELF_DISPATCH", "off");
        c.args(["check", "logs"]).current_dir(&root);
        match sid {
            Some(s) => c.env("CLAUDE_CODE_SESSION_ID", s),
            None => c.env_remove("CLAUDE_CODE_SESSION_ID"),
        };
        String::from_utf8_lossy(&c.output().unwrap().stdout).into_owned()
    };
    assert!(run(Some("sid-a")).contains("autoread: context was reconstructed"));
    assert!(!run(Some("sid-b")).contains("autoread: context was reconstructed"));
    assert!(run(None).contains("autoread: context was reconstructed"));
}

// ── update 통합 (설치 자동화 — clone 복원 경로) ───────────────────────────────

#[test]
fn update_restores_hooks_unless_disabled() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    // clone 직후 상황 재현: settings.json 부재 (.claude/는 git 비추적)
    fs::remove_dir_all(root.join(".claude")).unwrap();
    run_update(&root, &UpdateOptions { dry_run: false, force: false }).unwrap();
    assert!(settings_path(&root).is_file(), "update must restore hooks");
    // disabled면 update가 훅을 만들지 않음
    fs::remove_dir_all(root.join(".claude")).unwrap();
    autoread::run_disable(&root).unwrap();
    run_update(&root, &UpdateOptions { dry_run: false, force: false }).unwrap();
    assert!(!settings_path(&root).exists());
}

// ── e2e: 인수 없는 실행 = digest, ack 삭제 (v2.26) ─────────────────────────────

#[test]
fn e2e_bare_autoread_prints_digest_and_ack_is_gone() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    let out = assert_cmd::Command::cargo_bin("elf").unwrap().env("ELF_DISPATCH", "off").arg("autoread").current_dir(&root).output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("context was reconstructed (manual)"));
    assert_cmd::Command::cargo_bin("elf").unwrap().env("ELF_DISPATCH", "off").args(["autoread", "ack"]).current_dir(&root).assert().code(2);
}

// ── LogConvention §0 핵심 요약과 digest 상한 (S044 t28, t29) ─────────────────────

#[test]
fn digest_includes_logconvention_core_and_stays_under_cap() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    let d = autoread::build_digest_for(&root, "compact", true);
    assert!(d.contains("--- LogConvention §0 core summary"), "{d}");
    assert!(d.contains("S와 G 구분"), "core items present");
    assert!(!d.contains("## 1. 로그 파일 위치"), "only §0, not the body");
    assert!(!d.trim_end().ends_with("---"));
    assert!(d.chars().count() <= autoread::DIGEST_CAP);

    // 최악 조건: AGENTS 상시 의무 블록(다른 하네스) + 활성 8개 긴 Handoff + 큰 fulltext 2건
    for n in 2..=9 {
        write_active_log(&root, n, &"나".repeat(400));
    }
    fs::create_dir_all(root.join("0_Meta")).ok();
    fs::write(root.join("0_Meta/Big1.md"), "a".repeat(30_000)).unwrap();
    fs::write(root.join("0_Meta/Big2.md"), "b".repeat(30_000)).unwrap();
    declare_fulltext(&root, &["0_Meta/Big1.md", "0_Meta/Big2.md"]);
    let worst = autoread::build_digest(&root, "manual");
    assert!(worst.chars().count() <= autoread::DIGEST_CAP, "{}", worst.chars().count());
    assert!(worst.contains("autoread limit"));
    assert!(worst.contains("LogConvention §0 core summary"), "core never dropped");
    assert!(worst.contains("\nnext: "), "tail kept");
}

#[test]
fn digest_points_to_logconvention_when_core_section_is_missing() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    fs::write(root.join(".elf/managed/LogConvention.md"), "# LC\n\n## 1. 위치\n- body\n").unwrap();
    let d = autoread::build_digest(&root, "compact");
    assert!(d.contains("core summary not found"), "{d}");
    // 규약 파일이 없으면(qa 등) 블록도 안내도 없음
    fs::remove_file(root.join(".elf/managed/LogConvention.md")).unwrap();
    let d2 = autoread::build_digest(&root, "compact");
    assert!(!d2.contains("core summary"), "{d2}");
}

#[test]
fn outdated_hook_definition_is_detected_and_refreshed() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    assert!(autoread::hooks_outdated(&root).is_empty());
    // 이전 정의(startup 없는 matcher)로 설치된 상태 재현
    let text = fs::read_to_string(settings_path(&root)).unwrap();
    fs::write(settings_path(&root), text.replace("startup|compact|resume|clear", "compact|resume|clear")).unwrap();
    assert_eq!(autoread::hooks_outdated(&root), vec!["SessionStart".to_string()]);
    // update(또는 enable)가 elf 소유 항목을 최신 정의로 교체
    run_update(&root, &UpdateOptions { dry_run: false, force: false }).unwrap();
    assert!(autoread::hooks_outdated(&root).is_empty());
}

/// 배포 템플릿의 §0 핵심 요약: 모든 §참조가 실제 절을 가리키고, 길이가 예산 안(정본 KO, 번역 EN).
#[test]
fn template_logconvention_core_refs_resolve_and_size_is_bounded() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../templates/meta");
    for name in ["LogConvention.md", "LogConvention.en.md"] {
        let text = fs::read_to_string(dir.join(name)).unwrap();
        let start = text.find("\n## 0. ").expect("§0 heading") + 1;
        let end = start + text[start..].find("\n## 1. ").expect("§1 heading");
        let core = &text[start..end];
        assert!(core.chars().count() <= 3_000, "{name}: §0 is {} chars", core.chars().count());
        let mut refs = 0;
        for (i, _) in core.match_indices('§') {
            let tail = &core[i + '§'.len_utf8()..];
            let num: String = tail.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            let num = num.trim_end_matches('.');
            if num.is_empty() || num == "0" {
                continue;
            }
            refs += 1;
            let found = if num.contains('.') {
                text.lines().any(|l| l.starts_with(&format!("### {num} ")))
            } else {
                text.lines().any(|l| l.starts_with(&format!("## {num}. ")))
            };
            assert!(found, "{name}: §{num} has no matching section heading");
        }
        assert!(refs >= 10, "{name}: expected § references on summary lines, found {refs}");
    }
}

/// CLI 메시지와 AGENTS가 가리키는 `LogConvention §N`이 정본(한국어)의 실제 절인지 — 재배치 뒤 참조 깨짐 방지(S044 t31).
#[test]
fn logconvention_section_refs_in_cli_and_agents_resolve() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lc = fs::read_to_string(base.join("../templates/meta/LogConvention.md")).unwrap();
    let mut sources: Vec<(String, String)> = Vec::new();
    for e in fs::read_dir(base.join("src")).unwrap().flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "rs") {
            sources.push((p.display().to_string(), fs::read_to_string(&p).unwrap()));
        }
    }
    for name in ["AGENTS.md", "AGENTS.en.md"] {
        let p = base.join("../templates/root").join(name);
        sources.push((p.display().to_string(), fs::read_to_string(&p).unwrap()));
    }
    let mut checked = 0;
    for (file, text) in &sources {
        for (i, _) in text.match_indices("LogConvention") {
            let tail: String = text[i + "LogConvention".len()..].chars().take(8).collect();
            let Some(pos) = tail.find('§') else { continue };
            let num: String = tail[pos + '§'.len_utf8()..]
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            let num = num.trim_end_matches('.');
            if num.is_empty() {
                continue;
            }
            checked += 1;
            let found = if num.contains('.') {
                lc.lines().any(|l| l.starts_with(&format!("### {num} ")))
            } else {
                lc.lines().any(|l| l.starts_with(&format!("## {num}. ")))
            };
            assert!(found, "{file}: LogConvention §{num} has no matching section");
        }
    }
    assert!(checked >= 10, "expected many § references, found {checked}");
}
