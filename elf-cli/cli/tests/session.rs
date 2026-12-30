//! 세션 수명주기 통합: 구조 개편(P022): `2_Log/S/`, `2_Log/G/`, YAML 헤더, `--goal`, `close --from`, Registry.md.

use elf_cli::header::{self, Status};
use elf_cli::init::{InitOptions, run_init};
use elf_cli::session::{CloseOptions, SessionError, SessionNewOptions, find_log_root, run_session_close, run_session_new};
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
            categories: Vec::new(),
            lang: "ko-KR".into(),
            date: "2026-11-09".into(),
        },
    )
    .unwrap()
}

fn opts(title: &str, gov: bool) -> SessionNewOptions {
    SessionNewOptions { title: title.into(), date: "2026-11-09".into(), goal: format!("{title} 목표"), gov }
}

fn close(root: &Path, id: Option<&str>, body: Option<&str>) -> Result<elf_cli::session::CloseResult, SessionError> {
    run_session_close(root, &CloseOptions { id: id.map(str::to_string), body: body.map(str::to_string), date: "2026-11-10".into() })
}

#[test]
fn init_has_no_session_and_numbers_start_at_one_per_series() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    assert!(root.join("2_Log/S").is_dir());
    assert!(!root.join("2_Log/S/S001_log.md").exists(), "init creates no session");
    assert!(fs::read_to_string(root.join("2_Log/S/Registry.md")).unwrap().contains("| 세션 | status |"));
    assert!(!root.join("2_Log/Wiki/Session_Registry.tsv").exists());
    assert_eq!(run_session_new(&root, &opts("a", false)).unwrap().id, "S001");
    assert_eq!(run_session_new(&root, &opts("b", false)).unwrap().id, "S002");
    assert_eq!(run_session_new(&root, &opts("rule", true)).unwrap().id, "G001");
    assert!(root.join("2_Log/G/Registry.md").is_file());
}

#[test]
fn concurrent_session_new_yields_unique_numbers() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    let handles: Vec<_> = (0..8)
        .map(|i| {
            let r = root.clone();
            std::thread::spawn(move || run_session_new(&r, &opts(&format!("p{i}"), false)).unwrap().id)
        })
        .collect();
    let mut ids: Vec<String> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 8, "{ids:?}");
}

#[test]
fn goal_required_and_legacy_layout_refused() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    let mut o = opts("a", false);
    o.goal = "  ".into();
    assert!(matches!(run_session_new(&root, &o), Err(SessionError::BadTitle(m)) if m.contains("--goal")));
    fs::create_dir_all(root.join("2_Log/Archive")).unwrap();
    assert!(run_session_new(&root, &opts("a", false)).is_ok(), "an empty Archive/ is not the earlier layout");
    fs::write(root.join("2_Log/Archive/S007_log.md"), "# S007: old\n").unwrap();
    assert!(matches!(run_session_new(&root, &opts("b", false)), Err(SessionError::Legacy(_))));
}

#[test]
fn close_writes_header_keeps_file_in_place_and_reports_scoped_findings() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    run_session_new(&root, &opts("a", false)).unwrap();
    let p = root.join("2_Log/S/S001_log.md");
    fs::write(&p, format!("{}\n## t01: x\n\n### 목표 (Goal)\n- g\n\n### 관찰 (Observation)\n- o\n", fs::read_to_string(&p).unwrap())).unwrap();
    assert!(matches!(close(&root, None, None), Err(SessionError::Rejected(v)) if v.iter().any(|x| x.contains("LogConvention §5.2")) && !v.iter().any(|x| x.contains("approval"))));
    let r = close(&root, None, Some("---\nconclusion: '결론'\nuser_note: ''\n---\n")).unwrap();
    assert_eq!(r.log_rel, "2_Log/S/S001_log.md");
    assert!(r.warnings.iter().any(|w| w.contains("check (S001)") && w.contains("가설")), "{:?}", r.warnings);
    let (h, _) = header::parse(&fs::read_to_string(&p).unwrap()).unwrap();
    assert_eq!((h.status, h.conclusion.as_str()), (Status::Complete, "결론"));
    assert!(p.is_file(), "not moved");
    assert!(!root.join("2_Log/Archive").exists());
}

/// v3.11(S066 t01): 종료된 세션에 다시 실행 = conclusion, user_note 교체(status 그대로). 폐기된 세션 = 거부.
#[test]
fn close_on_a_complete_session_replaces_conclusion_and_user_note() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    run_session_new(&root, &opts("a", false)).unwrap();
    let p = root.join("2_Log/S/S001_log.md");
    let r = close(&root, None, Some("---\nconclusion: '처음 결론'\n---\n")).unwrap();
    assert!(!r.edited);
    // ID 없이 = 진행 중 세션이 없으므로 대상 없음(종료된 세션을 고치려면 ID 필수)
    assert!(matches!(close(&root, None, Some("---\nconclusion: 'x'\n---")), Err(SessionError::NoOpenSession)));
    // conclusion만 교체
    let r = close(&root, Some("S001"), Some("---\nconclusion: '고친 결론'\n---\n")).unwrap();
    assert!(r.edited);
    let (h, _) = header::parse(&fs::read_to_string(&p).unwrap()).unwrap();
    assert_eq!((h.status, h.conclusion.as_str(), h.user_note.as_str()), (Status::Complete, "고친 결론", ""));
    // user_note만 교체(conclusion 그대로)
    close(&root, Some("S001"), Some("---\nuser_note: '다음은 5층'\n---\n")).unwrap();
    let (h, _) = header::parse(&fs::read_to_string(&p).unwrap()).unwrap();
    assert_eq!((h.status, h.conclusion.as_str(), h.user_note.as_str()), (Status::Complete, "고친 결론", "다음은 5층"));
    assert!(fs::read_to_string(root.join("2_Log/S/Registry.md")).unwrap().contains("고친 결론"));
    // 빈 conclusion, 바꿀 키 없음, 허용되지 않은 키 = 거부(아무것도 쓰지 않음)
    for bad in ["---\nconclusion: ''\n---\n", "---\nhandoff: 'x'\n---\n", "---\ngoal: 'x'\n---\n"] {
        assert!(matches!(close(&root, Some("S001"), Some(bad)), Err(SessionError::Rejected(_))), "{bad}");
    }
    let (h, _) = header::parse(&fs::read_to_string(&p).unwrap()).unwrap();
    assert_eq!(h.conclusion, "고친 결론");
    // 폐기된 세션 = 거부
    let text = fs::read_to_string(&p).unwrap().replace("status: complete", "status: deprecated");
    fs::write(&p, text).unwrap();
    assert!(matches!(close(&root, Some("S001"), Some("---\nconclusion: 'y'\n---")), Err(SessionError::Rejected(v)) if v[0].contains("deprecated")));
}

#[test]
fn close_target_selection() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    assert!(matches!(close(&root, None, Some("---\nconclusion: 'x'\n---")), Err(SessionError::NoOpenSession)));
    run_session_new(&root, &opts("a", false)).unwrap();
    run_session_new(&root, &opts("g", true)).unwrap();
    assert!(matches!(close(&root, None, Some("---\nconclusion: 'x'\n---")), Err(SessionError::MultipleOpen(v)) if v.len() == 2));
    assert_eq!(close(&root, Some("G001"), Some("---\nconclusion: 'x'\n---")).unwrap().id, "G001");
    assert!(matches!(close(&root, Some("S009"), Some("---\nconclusion: 'x'\n---")), Err(SessionError::NotFound(_))));
}

#[test]
fn find_log_root_finds_2log_from_subdir() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    let sub = root.join("6_Exp");
    fs::create_dir_all(&sub).unwrap();
    assert_eq!(find_log_root(&sub).unwrap(), root);
}

#[test]
fn e2e_session_new_and_close() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    let out = assert_cmd::Command::cargo_bin("elf")
        .unwrap()
        .env("ELF_DISPATCH", "off")
        .args(["session", "new", "SNR 비교", "--goal", "파장별 SNR 비교"])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("created 2_Log/S/S001_log.md (S001)"));
    // --goal 없이 = usage 오류(clap)
    assert_cmd::Command::cargo_bin("elf").unwrap().env("ELF_DISPATCH", "off").args(["session", "new", "x"]).current_dir(&root).assert().code(2);
    // 종료 파일 없이 = 거부(exit 3)
    assert_cmd::Command::cargo_bin("elf").unwrap().env("ELF_DISPATCH", "off").args(["session", "close"]).current_dir(&root).assert().code(3);
    let f = root.join("close.md");
    fs::write(&f, "---\nconclusion: '810 nm 최적'\n---\n").unwrap();
    let out = assert_cmd::Command::cargo_bin("elf")
        .unwrap()
        .env("ELF_DISPATCH", "off")
        .args(["session", "close", "--from"])
        .arg(&f)
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("status complete"));
    // 종료된 세션 고치기(ID 지정)
    fs::write(&f, "---\nconclusion: '810 nm 최적(재확인)'\n---\n").unwrap();
    let out = assert_cmd::Command::cargo_bin("elf")
        .unwrap()
        .env("ELF_DISPATCH", "off")
        .args(["session", "close", "S001", "--from"])
        .arg(&f)
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("updated S001"));
}

#[test]
fn e2e_outside_project_exits_1() {
    let tmp = tempdir().unwrap();
    assert_cmd::Command::cargo_bin("elf")
        .unwrap()
        .env("ELF_DISPATCH", "off")
        .args(["session", "new", "x", "--goal", "g"])
        .current_dir(tmp.path())
        .assert()
        .code(1);
}

/// v3.11(S066 t02): 같은 구조의 `elf update`도 Registry.md를 이 판의 형식으로 다시 만듦(열 이름, 진행 중 = goal).
/// 그러지 않으면 갱신 직후 `check logs`가 "Registry.md differs" 경고를 출력함.
#[test]
fn update_regenerates_a_stale_registry() {
    let tmp = tempdir().unwrap();
    let root = new_project(tmp.path());
    run_session_new(&root, &opts("a", false)).unwrap();
    let reg = root.join("2_Log/S/Registry.md");
    let fresh = fs::read_to_string(&reg).unwrap();
    let stale = fresh.replace("| 세션 | status | 결론(진행 중은 목표) |", "| 세션 | status | 결론 또는 handoff |").replace("| a 목표 |", "| - |");
    assert_ne!(stale, fresh);
    fs::write(&reg, &stale).unwrap();
    assert!(elf_cli::validate::run_validate(&root).unwrap().warnings > 0, "stale Registry is reported");
    let r = elf_cli::update::run_update(&root, &elf_cli::update::UpdateOptions { dry_run: false, force: false }).unwrap();
    assert_eq!(fs::read_to_string(&reg).unwrap(), fresh);
    assert!(format!("{r:?}").contains("Registry.md regenerated"), "{r:?}");
    assert_eq!(elf_cli::validate::run_validate(&root).unwrap().warnings, 0);
}
