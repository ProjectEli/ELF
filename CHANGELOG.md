# Changelog

User-facing highlights for the `elf` CLI: new features, new options, and changes
that affect your projects. (Exhaustive internal history is kept separately by the
maintainer.) The matching section is shown on each GitHub Release.

## [3.11.5] - 2026-12-31

### Changed
- **`LLMcliche.md` §6: a shorter line on word-for-word translation.** The line added in 3.11.0 now only says to
  write in the language's own words. The Korean version names three phrases as examples (one new: a verb that was
  used for publishing, exporting, printing and computing alike) without a list of replacements. The Korean
  `AGENTS.md` digest carries the same clause.

## [3.11.4] - 2026-12-16

### Fixed
- **Release publishing is no longer affected by a timing gap on GitHub.** The release job downloaded an artifact
  right after uploading it, and when the upload was not visible yet the job failed (3.11.0, first attempt) or the
  release lacked `dist-manifest.json` (3.11.3). The job now downloads the build artifacts first and attaches the
  manifest it made itself. The `elf` binaries and installers are unchanged.

## [3.11.3] - 2026-12-16

### Changed
- **CLI messages no longer use em dashes.** Where a message joined two parts with an em dash, it now uses a colon
  or a semicolon (for example `dry-run: nothing written`). The comment lines of the managed `.gitignore` block and the
  `elf tsa` git hook text changed the same way, so the next `elf update` replaces that block and refreshes the
  hooks. The messages of the compatibility mode for 2.27-layout projects are unchanged.

## [3.11.2] - 2026-12-16

### Fixed
- **`elf update` gives a usable way back in a folder that is not a git repository.** When a change of line needs
  approval, the summary used to say "undo: git (revert the update commit)" and told the AI agent to commit the
  update, even where there is no git. In such a folder it now says to copy `.elf/` and `AGENTS.md` aside before
  approving and to put the copies back to undo, and the agent instruction no longer mentions a commit. Git
  repositories get the same summary as before.

## [3.11.1] - 2026-12-16

### Fixed
- **`elf log show` labels the `handoff` line of logs made before 3.11.** That line is no longer updated, so in a
  session that was ongoing when the project moved to 3.11 it can describe a state that has passed. It is now shown
  as `handoff (before 3.11, not updated; the state is in the trials)`, and for a deprecated session as
  `handoff (deprecation reason, before 3.11)`. The header itself is unchanged.

## [3.11.0] - 2026-12-14

### Added
- **A closed session can be corrected.** `elf session close <ID> --from <file>` on a session that is already
  complete replaces the `conclusion` and `user_note` given in the file. The status stays `complete` and
  `Registry.md` is regenerated. The id is required for this, and a deprecated session is refused.
- **`elf trial new` prints the goal of the session**, so that new work can be compared with it.

### Changed
- **The agent opens and closes sessions on its own judgment.** Closing a session no longer needs the user's
  approval of the conclusion. The rule documents now say: one session covers one goal; when new work falls
  outside the goal, the agent opens a new session; it closes the earlier session it opened if that one is
  finished and leaves it open if it is not; it asks the user when unsure. After closing, the agent tells the
  user which session was closed and its conclusion. `user_note` is filled only with words the user gave.
  The stop for the user's confirmation after Phase 1 of a trial is unchanged. (`AGENTS.md`, `LogConvention.md`
  §5 and §5.2, `AI_PARA_Framework.md`)
- **The log header no longer has `handoff`.** A new session log has six keys (created, modified, status, goal,
  conclusion, user_note). Progress is read from the trials instead: `elf log show <ID>` lists the trials with
  their phase, and `elf autoread` shows, for each ongoing session, its goal, the trials without Phase 2, the last
  trial with its phase, and the first line of the last interpretation. Remaining work goes in Phase 1 of the next
  trial or in a planning document. Logs made with 3.10 or earlier keep their `handoff` line; it is read as it is
  and never changed.
- A `handoff` key in a `--from` file or a close file is ignored with a notice (no error).
- `elf session close` warns about trials without Phase 2 instead of pending items in the handoff.
- `elf log` and `Registry.md` show the goal for an ongoing session. `elf update` regenerates `Registry.md` in the
  new format.
- Deprecating a whole session writes the reason and the replacement in `conclusion`. Sessions deprecated earlier
  keep them in the handoff.
- **`LLMcliche.md` §6: write the meaning, not a word-for-word idiom.** One more style line: in a language other
  than English, write the meaning in that language's own words instead of translating an English idiom such as
  "on the spot" or "in place" word for word. The Korean version names the two Korean phrases that came from such
  translations. The `AGENTS.md` digest carries the same rule in one clause. The Korean documents and the CLI
  help no longer use these phrases.

## [3.10.0] - 2026-12-09

### Added
- **Rule for absence claims.** `EliRule.md` §3 gets rule 14: write what was not found as "not in this source", with
  the scope checked; write "does not exist" only when everything was checked; name the material needed to confirm
  it. The `AGENTS.md` digest and the `qa` preset `AGENTS.md` (§7) carry the same rule. Existing rule numbers are
  unchanged.
- **Wiki entries may cite a trial by number.** `AI_PARA_Framework.md` §2.3: a Wiki summary still links to the
  original log; when a specific trial is the evidence, add its number (`t03` form). A link to the trial is not
  required.

### Changed
- **Wiki documents can be updated in any session.** The rule that `2_Log/Wiki/` is updated only in a G session is
  removed (`AI_PARA_Framework.md` §2.3, `LogConvention.md` §1). User approval is still required, and a Wiki update
  is still not part of closing a session.
- **`LLMcliche.md`: style and formatting that apply in any language.** A new §6 has five lines: state claims
  directly and in the positive, use one term for one thing, join clauses by starting a new sentence (no em dash),
  keep commas for plain lists where possible, avoid bold where possible. The vocabulary sections (§1 to §5) still
  apply to English output only. `EliRule.md` §3 rule 11 and the Korean `AGENTS.md` digest say so in one clause.
  `harness` as a noun (test harness, agent harness) is listed as allowed. The structural-habit items of §2 apply
  to prose, not to the list format of rule and reference documents. The document itself no longer uses em dashes
  or bold for emphasis.
- **The managed documents and this changelog no longer use em dashes.** The rule documents and templates (Korean
  and English) and the past entries of this file now have a colon, parentheses or a new sentence where an em dash
  stood. Wording and section numbers are unchanged; some headings changed their punctuation (for example
  ``#### `.elf/`: ELF control area``). Two past entries that quoted CLI output with em dashes now describe that
  output in words.

## [3.9.3] - 2026-11-11

### Fixed
- **The daily patch check uses the latest release instead of the 2 MB release list.** Once a day `elf` asks GitHub
  which release is the latest (a few kilobytes) and downloads it when it is a newer patch of the project's line.
  Releases follow one line at a time, so an older line gets no new patches; the full list is read only when an
  older line that is not stored is needed for the first time. On a slow network the check used to time out almost
  every day.

## [3.9.2] - 2026-11-11

### Fixed
- **`elf self update` finds the latest release without the 2 MB release list.** It asks GitHub's `releases/latest`
  redirect (a few kilobytes) instead of the full release list, which had grown to 2 MB and could not be read within
  the time limit on a slow network. When the latest release cannot be found, nothing changes and the error says so;
  it no longer reports "already up to date" from an old list.
- The cleanup message for a version that is in use no longer repeats its reason.

## [3.9.1] - 2026-11-11

### Fixed
- **Downloads into the version store resume instead of failing on a slow network.** A release download (by
  `elf self update`, `elf self install`, or the first command in a project whose version is missing) used to stop
  after 2 minutes even while data was still arriving. It now resumes where it stopped with a range request, each
  attempt up to 2 minutes and at most 20 attempts, and stops only when two attempts in a row receive nothing. The
  sha256 check is unchanged.

## [3.9.0] - 2026-11-11

### Changed
- **Every version runs from its own folder.** Installed versions live in `~/.elf/versions/vX.Y.Z/`; the `elf` on
  PATH is a launcher that picks a version and hands the command to it. `elf self update` downloads the new release
  into its own folder, checks its sha256 and that it runs, and then switches the default version
  (`~/.elf/current`). It no longer replaces the running `elf` while downloading, so a project open in another
  window is not interrupted by an update.
- **Each project runs its own version.** A project on an older line of the same structure generation now runs that
  line's version (downloaded when missing) instead of the newest `elf`, so an update does not change how it behaves
  until `elf update` moves it. When that version cannot be obtained, the default version runs it, as before, with a
  daily note.

### Added
- **The version store cleans itself.** During `elf self update` and `elf self install`, each line keeps only its
  newest patch, and other lines are kept when they are the default line or were used in the last 30 days. A file in
  use is skipped; a removed line is downloaded again when a project needs it.
- `elf check version` shows the default version, the launcher and how many versions are stored.

### Upgrading
- Update to 3.9 once with `elf self update` (this last update still uses the old installer path). The first run of
  3.9 moves itself into the version store; after that, updates never replace the running `elf`.

## [3.8.1] - 2026-11-11

### Changed
- **`qa` preset: a shorter `AGENTS.md`.** The rules are the same; the Korean file is about a quarter shorter and the
  English one about 28% (5,807 characters), with repeated sentences merged and examples made general. `elf update`
  refreshes it.

## [3.8.0] - 2026-11-11

### Changed
- **`qa` preset: `archive/` keeps finished bundles.** A bundle with nothing more to add moves to `archive/` with
  `status: archive` and stays in recall. A bundle that was wrong or is replaced moves there with the new value
  `status: deprecated` (and a `> Replaced by:` line when there is a replacement); recall leaves it out by default.
- **`qa` preset: category rules, user templates and work folders.** `<category>/README.md` holds the rules of that
  category (it wins over `0_Meta/ProjectRule.md`, which wins over `AGENTS.md`), `0_Meta/templates/<category>.md`
  is used instead of the managed template for that category, folders starting with `_` are tools or work areas,
  and other subfolders are reference material. The rolling-capture rule no longer assumes a particular tool's
  conversation files.

### Added
- **`elf check logs` checks `qa` bundles.** It no longer skips a `qa` project: it checks the frontmatter, the
  category and status against the folder, the names, letters used twice on one date, and the paths on related and
  replaced-by lines (all warnings), and fixes a path to a bundle moved to or from `archive/` (turn off with
  `"fix_links": false`).

### Upgrading
- `elf update` refreshes `AGENTS.md` and the bundle template of a `qa` project. Existing bundles need no change.

## [3.7.0] - 2026-11-11

### Added
- **`elf check logs` fixes the links of moved documents.** A document moved into a subfolder such as `Archive/`
  keeps links written for its old folder. When adding or removing one `../` finds the file inside the project, and
  only one of the two does, `elf check` and `elf check logs` rewrite that link (only the path changes) and print a
  `fixed` line per file. `### Files` paths in ongoing logs that start with `../` are fixed the same way.
  `elf trial write`, `elf session close` and the autoread hooks only say that `elf check logs` can fix them. To only
  report, set `"fix_links": false` in `.elf/config.json`; `elf check setup` shows the setting.
- **Broken links are checked in all project documents and for every file type.** Besides the session logs,
  `elf check logs` checks the other Markdown documents of the project (`Archive/` included, folders whose names start
  with `.` skipped) and links to images, scripts and data, one warning line per document. A broken `.md` link in a
  log is still an issue.
- **Paths outside the project are reported.** In ongoing logs, a link or a `### Files` path that points outside the
  project (an absolute path outside it, `%VAR%`, `$VAR`, `~/`, or `../` beyond it) gets a warning when Phase 2 is
  written and in `elf check logs`. Inside a git repository the limit is the repository root (the nearest folder
  above with `.git`), so a project kept in a subfolder can cite the other files of the repository.

### Changed
- A link is a relative path in `](…)` that ends in a file extension or `/`, with only a quoted title after it.
  Bracketed text followed by a remark in parentheses is no longer read as a link.
- `### Files` no longer reports a range such as `fig_p1~p5.png` or a folder name alone such as `supp/`.
  `%TEMP%/…` and similar paths are reported as outside the project instead of missing.

### Upgrading
- The first `elf check logs` after updating the CLI can rewrite many links in an existing project and prints each
  file; review the diff and commit it. This also applies to a project on an earlier line, because the installed
  `elf` runs it.

## [3.6.0] - 2026-11-10

### Changed
- **New projects no longer get a `CLAUDE.md`.** Claude Code 2.1.277 or later reads `AGENTS.md` directly when there is
  no `CLAUDE.md`, so `AGENTS.md` is the only agent entry file (research and `qa` presets). An existing `CLAUDE.md` is
  never modified or removed. `elf check files` now reports `AGENTS.md` alone as fine, and warns when a `CLAUDE.md` or
  `CLAUDE.local.md` exists without a `@AGENTS.md` line, because Claude Code then reads that file instead of
  `AGENTS.md`. With an older Claude Code, or a session that cannot read `AGENTS.md`, create a `CLAUDE.md` with the
  line `@AGENTS.md`.

### Added
- **The Files table of a trial is checked.** When Phase 2 is written, `elf trial write` warns (it does not refuse)
  about a path in backticks in the `### Files` table that exists neither relative to the project root nor to the log
  folder; `elf check logs` reports the same for ongoing logs. Bare file names, placeholders and descriptions are not
  checked.

### Upgrading
- 3.6 is a new line. A project on an earlier line keeps working with the installed `elf` and gets a daily note that
  `elf update` can move it after you approve. The `.gitignore` block loses its `CLAUDE.md` comment line.

## [3.5.1] - 2026-11-10

### Fixed
- **A project on an earlier line is no longer blocked.** After you updated `elf` to a new line, writing in a project
  still on the previous line could refuse with "commands that write refuse" when that line's version was not at hand
  (a release list fetched earlier the same day, or offline). Now a project on a lower line of the same structure
  generation runs with the installed `elf` as is: nothing is downloaded or refused, the project's ELF files stay on
  their line, and once a day a note says that `elf update` can move it after you approve. Writes are refused only when
  the project is on a higher line than the installed `elf` and that line cannot be obtained (`elf self update` fixes
  it).
- When a higher line is needed, `elf` fetches the release list again if that day's list lacks the project's version
  (at most once an hour), downloads the recorded version directly when the list cannot settle it, and names the real
  cause when it still fails. `elf self install <line>` also fetches the list again when that day's list lacks the line.

## [3.5.0] - 2026-11-10

### Changed
- **`LogConvention.md` is about a third shorter** (Korean 21,090 → 14,029 characters, English 37,523 → 22,875). The
  "What the tool does" parts keep only what the agent must not do by hand and which command to use; format and
  behavior details are left to the command output, `elf <command> --help` and the docs. §7 (migration) keeps the
  criteria for filling the decision file; the procedure is in the `elf update` output and docs/projects. The English
  version no longer repeats the trial template. Rules, section numbers and titles are unchanged, so
  `LogConvention §N` references in your files still point to the same rule.
- **The English `AGENTS.md` is shorter** (6,193 → 5,771 characters) with the same items.
- **Rules state their purpose in one short clause** where it is not self-evident (in `EliRule.md`, `LogConvention.md`
  and `AGENTS.md`), for example why Raw data is read-only, why refinements are separate trials, or why deprecated
  content is opened only on request. A rule that carries its reason is applied correctly in cases it does not list.
- **Shipped files are kept within Claude Code's default limits.** ELF's own test suite now fails a release when a
  file it ships exceeds them: 200 lines for each file loaded every session (`AGENTS.md`, `CLAUDE.md`), 10,000
  characters for the autoread digest, 40,000 characters for each rule document.

### Upgrading
- 3.5 is a new line. A project on an earlier line keeps running with that line until you run `elf update` there: it
  prints a summary and an approval code and moves the project after the user approves. The managed files are replaced
  as usual; a `LogConvention.md` or `AGENTS.md` you edited is kept, with the new version beside it as `.elf-new`.

## [3.4.0] - 2026-11-10

### Changed
- **English projects are fully English** ([#9](https://github.com/ProjectEli/ELF/issues/9)). A project created with
  `--lang en-*` now contains no Korean text:
  - The rule documents (`EliRule.md`, `LogConvention.md`, `AI_PARA_Framework.md`, `LLMcliche.md`,
    `highIFjournals.md` in `.elf/managed/`, and the root `AGENTS.md`) are the English versions at the same paths, and
    they are the canonical rules the AI agent follows in that project. The separate English reading copies
    (`*.en.md`) are gone.
  - `elf session new`, `elf trial new` and `elf trial write` use English templates: `### Goal`, `### Conditions`,
    `### Hypothesis`, `### Prediction`, `### Observation`, `### Interpretation`, `### Lessons`, `### Files`, and the
    first interpretation line `Prediction match: match / partial / mismatch`. Both heading forms are read as the
    same section in every project, so existing logs stay valid; a section written in the other form is corrected to
    the project's form, and messages name sections in the project's language. `elf deprecate --section` accepts
    either name.
  - The `.gitignore` block, `.editorconfig`, `CLAUDE.md`, deprecation markers (`(deprecated S001-D01)`, `reason:`,
    `replaced by:`), the `elf session close` file example and the `qa` preset files are in English.
  - Korean projects are unchanged. Languages other than English keep the Korean set.
- **`AGENTS.md` names the current rule location.** The duty to re-read the canonical rules after a context rebuild
  pointed to `0_Meta/`, where the rules lived before 2.15; it now points to `.elf/managed/` and
  `0_Meta/ProjectRule.md`, and so does the closing line of `elf autoread`. The `CLAUDE.md` pointer for new projects
  says the same (an existing `CLAUDE.md` is never changed).
- `elf self update` messages are in English.

### Upgrading
- 3.4 is a new line. A project on an earlier line keeps running with that line until you run `elf update` there: it
  prints a summary and an approval code and moves the project after the user approves.
- In an English project `elf update` replaces the Korean rule documents and templates with the English ones (an
  edited file keeps your version and gets the new one beside it as `.elf-new`) and removes the old `*.en.md` copies
  you did not edit. Logs are not rewritten; deprecation markers written before 3.4 keep working. An existing
  `CLAUDE.md` is never changed.

## [3.3.0] - 2026-11-10

### Changed
- **The communication rules now reach the agent in every context.** Measured on Claude Code transcripts, the agent had
  read `EliRule.md` before its first file write in only 15 to 25% of working stretches, so the rules needed in every
  response (EliRule §3: language, style, no metaphors, sentence endings, no emojis, tables, abbreviations, sources,
  typography) were often missing. `AGENTS.md`, which Claude Code always loads, now carries a short digest of them as
  its first standing duty; EliRule §3 stays the canonical text.
- **`EliRule.md` is about half as long** (14,151 → 7,316 characters in Korean). It keeps only current rules: the file
  ownership table and command details are left to `AGENTS.md` and the docs, the log rules to LogConvention, and
  background explanations are removed. The old `→ see` cross-reference notation (§2.5), which disagreed with the
  LogConvention link rules, now points to LogConvention §4. **Section and rule numbers are unchanged**, so references
  such as `EliRule §2.8` or `EliRule §3 rule 13` in your files still point to the same rule.

### Upgrading
- 3.3 is a new line. A project on an earlier line keeps running with that line until you run `elf update` there: it
  prints a summary and an approval code and moves the project after the user approves. The managed files are replaced
  as usual; an `EliRule.md` or `AGENTS.md` you edited is kept, with the new version beside it as `.elf-new`.

## [3.2.0] - 2026-11-10

### Changed
- **Several sessions may be in progress at once.** The rule of one in-progress session per series is lifted
  (LogConvention), so parallel work can keep one session per task. `elf check logs` now reports the number of ongoing
  sessions as information instead of a warning. With several ongoing sessions, trial commands still ask you to pick
  one with `--session`.
- **`elf check logs` no longer re-checks the header of a completed log.** An empty `conclusion` or pending items left in
  the `handoff` are checked when the session is closed (`elf session close` requires a conclusion and warns about
  pending items), not every time afterwards: a closed log is a past record with no command to change its header, so
  repeating those warnings only added noise, for example on logs migrated from 2.27.

### Upgrading
- 3.2 is a new line. A project on an earlier line keeps running with that line until you run `elf update` there: it
  prints a summary and an approval code and moves the project after the user approves.

## [3.1.0] - 2026-11-10

### Changed
- **Closing a session changes only a line or two in `.vscode/settings.json`.** The explorer nesting used to list every
  closed log on one long line, so the whole line changed in each commit. Closed logs are now listed one per line, each
  linked to the previous one (`"S001_log.md": "S002_log.md"`). VS Code still shows them all under `Registry.md`, and
  in-progress logs stay visible. Only the nesting keys are rewritten: your other settings and any nesting patterns you
  added keep their order, indentation and text. The first update after moving to 3.1 rewrites the old one-line value
  once.

### Upgrading
- 3.1 is a new line. A project on the 3.0 line keeps running with elf 3.0.x until you run `elf update` there: it
  prints a summary and an approval code and moves the project to 3.1 after the user approves.

## [3.0.2] - 2026-11-10

### Fixed
- **`elf update` brings a project made with any 2.x version to 3.0.** Checked with projects made by every 2.x
  release: the generator of 2.0 to 2.3 and the CLI from 2.4.0 to 2.28.1.
  - Projects of 2.0 to 2.3 (made by the generator) and of 2.4.0 have no `.elf/`. `elf update` now recognizes them
    from the ELF rule files in `0_Meta/`, creates `.elf/`, and migrates their logs from the old locations
    (`5_Exp/53_Analysis/Logs/`, `7_Log/`) and old folder names (`9_Archive`, `1_Wiki`, `2_Wiki`). Before, they were
    reported as not an ELF project, or only their logs were migrated.
  - Projects of 2.14 or earlier keep the rules in `0_Meta/` and the stubs in a root `templates/`. `elf update` now
    moves them to `.elf/managed/`. Before, it created new copies beside the old ones and pointed to installing 2.15.1.
  - ELF files no longer used (`.claudeignore`, `.elf/managed/templates/Archive/sessionTemplate_v1.md`, the old
    gallery scripts) are removed. Before, they were left with a warning.

  An ELF file is replaced or removed only when it is exactly as that version delivered it. A file you edited is kept,
  and a moved rule gets the new version beside it as `<file>.elf-new`. `elf check version` reads a 2.0 to 2.4.0
  project as the 2.27 line. See [From any 2.x version](docs/projects.md#from-any-2x-version).

## [3.0.1] - 2026-11-10

### Fixed
- **Migration report line numbers.** The changed links and code spans listed by `elf update` (and in `changes.tsv` of
  `elf update --dry-run --out`) now give the line that changed. Before, when the same text appeared unchanged on an
  earlier line of the file, that earlier line was reported, so restoring a history note by its line number could edit
  the wrong line.
- **A recomputed path to a folder keeps its trailing `/`.** A link or code span such as `../../docs/` became
  `../../../docs`; it now becomes `../../../docs/`. The target was already correct.

## [3.0.0] - 2026-11-10

The official release of the 2.28 structure, with an ELF version per project. 2.28.0 and 2.28.1 introduced the log
layout of this release (logs fixed in `2_Log/S/` and `2_Log/G/` with a YAML header) as a minor version; they are now
marked as pre-releases on GitHub, and 3.0.0 is the official release of that structure. A project already updated with
2.28.x needs no new migration: 2.28.x counts as the 3.0 line. Notes and docs keep saying "2.28" where the log layout
changed.

### Added
- **An ELF version per project.** The project manifest records the ELF version the project uses (`elf_version`,
  written only by `elf init` and `elf update`). The `elf` on PATH reads it and runs every command in the project with
  that line (MAJOR.MINOR) from the version store `~/.elf/versions`, passing on the arguments, output, and exit code.
  The first command in such a project downloads the release after checking its sha256, and once a day `elf` looks for
  a newer patch of the line. A project still in the 2.27 layout runs with the newest 2.27 release, so updating the CLI
  changes nothing in it; if that release cannot be downloaded, the built-in 2.27 compatibility mode runs instead.
  `elf self …`, `elf init`, `elf update`, and `elf check version` always run with the `elf` on PATH, and
  `ELF_DISPATCH=off` turns the hand-over off. See [Versions per project](docs/reference.md#versions-per-project).
- **Version store commands**: `elf self list [--available]`, `elf self install <version or line>`,
  `elf self uninstall <version>`, `elf self prune`.
- **`elf update --to <line>`, with the user's approval for a change of line.** Without `--to`, the target is the line
  of the `elf` on PATH. Within the same line, `elf update` refreshes the managed files at once. A move to a higher line
  writes nothing at first: it prints a summary and a six-character approval code and exits 3, and after the user
  approves, `elf update --to <line> --approve <code>` applies it (the code stops matching if anything changed in
  between). Run in a terminal, `elf update` asks [y/N] instead. Moving to a lower line is refused, and a migration
  goes one structure generation at a time. In a project still in the 2.27 layout, `elf update --to 2.27` refreshes the
  managed files with elf 2.27.x without migrating.
- **Migration preview**: `elf update --dry-run --out <folder>` writes the result files of the migration and tables of
  the 7 header values per log (with where goal and conclusion came from), the recomputed links and code spans (with
  the line in the new file), and the mentions of old log paths and removed files outside links, scripts included.
- A migration guideline in [Creating and updating projects](docs/projects.md#migrating-the-log-layout-228).

### Changed
- `elf check version` shows the CLI's line and structure generation, the project's pinned version and the line it
  resolves to, the version store, and which `elf` runs the project. A project on an older line or in the 2.27 layout
  gets a recommendation to run `elf update` (with the approval step), and the autoread digest carries the same line.
- The migration lists each changed code span with its file and line, the logs whose conclusion starts with a status
  word (such as 완료 or 보관), and the files that still mention moved or removed files, scripts first. Link
  recomputation and the mention check cover only the files tracked by git.
- A project manifest schema newer than the CLI is reported, and the commands that write refuse until `elf self update`.
- `.gitignore` managed block: Python caches (`__pycache__/`, `*.py[cod]`) and a note at the end of the block.
  `elf check files` and `elf update` give the block's line range when it was edited.

### Upgrading
- From 2.27 or earlier: `elf self update`. Nothing changes in your projects until you migrate one of them with
  `elf update`, following the guideline.
- From 2.28.x: `elf self update`. Projects updated with 2.28.x keep working; `elf update` refreshes their managed files
  without the approval step (same line).
- A PC that still has elf 2.28.1 or older has no launcher: run `elf self update` there before pulling a project that
  was moved to 3.0 or later.

## [2.28.1] - 2026-11-10

### Fixed
- **Updating the CLI no longer stops recording in projects that are not migrated yet.** With 2.28.0, `elf self update`
  made every project still in the 2.27 log layout refuse the commands that write logs until `elf update` migrated it.
  Now the switch happens per project, when you run `elf update` there: until then the log commands work as in 2.27.4
  (`elf session new "<title>"`, `elf session close` moving the log to `Archive/`, `elf trial new --from` with a first
  `> **Handoff**:` line, `elf deprecate` with `Deprecated/` and `purge`, `elf validate`), the autoread digest lists the
  ongoing sessions' Handoff again, and `elf check logs` runs the 2.27 checks with an info line about the migration
  instead of an issue. Each write prints a one-line note. The new-structure commands (`elf trial write`, `elf log`,
  `elf deprecate show`, `session new --gov`, `session close --from`) explain that they are available after the
  migration (exit 3). Migrated and new projects behave exactly as in 2.28.0.
- 2.28.0 is marked as a pre-release on GitHub, so `elf self update` from 2.27 goes to 2.28.1.

## [2.28.0] - 2026-11-10

A structure release: session logs get a fixed location and a YAML header, and records are written through commands
that check before writing. Projects made with 2.27 or earlier are migrated once by `elf update`; see
[Creating and updating projects](docs/projects.md#migrating-the-log-layout-228). After a project is updated, every PC that works
on the same repository needs `elf self update` before pulling (2.27 and older refuse to update a 2.28 project).

### Changed
- **Log layout**: logs live in `2_Log/S/` (research sessions) and `2_Log/G/` (governance sessions: changes to rules,
  structure, templates, or tool settings) and are never moved. The status is in a YAML header with seven keys in a
  fixed order (`created`, `modified`, `status`, `goal`, `handoff`, `conclusion`, `user_note`; status `ongoing`,
  `complete`, `deprecated`). `Registry.md` in each folder, generated from the headers by every command that changes a
  log, replaces `2_Log/Wiki/Session_Registry.tsv`; in VS Code, closed and deprecated logs fold under it.
- **`elf session new "<title>" --goal "<goal>" [--gov]`**: the goal is required; `--gov` creates a governance session.
  `elf init` no longer creates `S001`.
- **`elf session close [ID] --from <file>`**: the file holds a YAML block with `conclusion` (required), `user_note`,
  and `handoff`. The status becomes `complete` and the file stays in place.
- **Trials**: `elf trial new "<title>" [--from <file>]` creates a trial (Phase 1 template, or Phase 1 from the file);
  the new `elf trial write [tNN] --from <file>` writes Phase 1 (revisable until Phase 2 exists) or Phase 2 (once).
  Everything is checked before writing and all reasons are printed (exit 3, nothing written): missing or out-of-order
  sections, both phases in one file, template text left, a Phase 1 revision after outputs of the session appeared in
  `6_Exp/`, a Phase 2 while a new figure in `6_Exp/64_Viz/S###/` is not embedded. Exact synonyms of section names are
  corrected and reported. A YAML block at the top of the file (`handoff` only) replaces the header handoff; it
  replaces the `> **Handoff**:` first line of 2.27.4.
- **`elf deprecate`**: deprecated content is removed from the document and kept compressed in
  `.elf/deprecated/<ID>.md.xz` (standard xz, tracked by git); a neutral marker line stays. `elf deprecate show <ID>`
  prints the original, `--restore <ID>` puts it back. Commit the document and the store file together.
- **`elf check`**: a new `version` scope (the CLI, the project manifest, and a one-line verdict: `elf update` or
  `elf self update`), run first; the version items left `setup` and `files`. `logs` checks the header format and
  values, `Registry.md`, and deprecation markers against store files.
- **Project manifest**: `.elf/manifest.json` (schema `elf-manifest/2`) records `elf_version`; `.elf/version` is
  removed. Commands that write logs, and `elf update`, refuse while the project is newer than the CLI by MAJOR.MINOR.

### Added
- **Log layout migration in `elf update`**: requires a clean git tree; plans first and, on any warning, writes only the
  decision file `.elf/runtime/migration.yaml` (status fields to fill, files to fix) and exits 3; the next `elf update`
  applies everything at once. Header fields outside the seven keys are kept as one body line under the title, links
  and single-path code spans are recomputed when they point to an existing file, old deprecation records become store
  files, and a log that an older CLI creates in `2_Log/` later is moved under the next free number. A folder with
  `2_Log/` but no `.elf/` is migrated too.
- **`elf log`** (one line per session) and **`elf log show <ID> [tNN]`** (header and trial list, or one trial).

### Removed
- `elf session fix-headers`, `elf deprecate purge`, the TSV session registry, and exit code 5 (escalation for an
  unreadable registry).

The managed `AGENTS.md`, `LogConvention.md`, `EliRule.md`, `AI_PARA_Framework.md` (KO and EN) and the session and
trial templates follow the new structure; run `elf update`.

## [2.27.4] - 2026-11-01

### Added
- **`elf trial new "<title>" --from <file>`**: appends a trial whose body was written to a file
  (with an editor or an agent's file-writing tool), so the text never passes through the shell:
  backticks, `$`, quotes and backslashes arrive unchanged, and the log does not have to be read
  first. Previously the stub was appended and then filled by editing the log, which failed when
  long text was passed through shell quoting. If the first line of the file is
  `> **Handoff**: …`, it replaces the header Handoff. The body is checked first and nothing is
  written on a problem (exit 3 with the reasons): headings above `###`, missing Phase 1 sections,
  only some Phase 2 sections, non-canonical section names or order, or template text left in a
  Phase 1 section. A body with Phase 1 sections only gets the Phase 2 sections from the template.
- The managed `AGENTS.md` and `LogConvention.md` (KO and EN) mention `--from`; run `elf update`.

## [2.27.3] - 2026-11-01

### Fixed
- **tsa hooks shared with another tool**: `elf update` does not edit a hook without the ELF marker,
  so such a hook could keep calling a command removed in 2.26 and fail without notice (git ignores
  a failing post-commit hook). `elf check files` now warns when a pre-commit or post-commit hook
  without the marker calls `tsa stamp`, `tsa record --staged`, `--backfill` or `validate --strict`,
  and names the replacement (`tsa`, `tsa record`, `--all`, `check logs`). `elf tsa status` shows
  the same.
- **`CLAUDE.md` link check**: `elf check files` reported `CLAUDE.md → @AGENTS.md pointer connected`
  whenever the text `@AGENTS.md` appeared anywhere, including inside backticks, where Claude Code
  does not import it (so `AGENTS.md` was not loaded). The check now follows Claude Code's import
  parsing: `@AGENTS.md` (or `@./AGENTS.md`) counts only outside code spans, code blocks and HTML
  comment blocks, at the start of a line or after a space, and followed by a space or the end of the
  line. A mention that is not imported is a warning.
- **autoread digest without a duplicate**: Claude Code reloads the root `CLAUDE.md` after a
  compaction, so the `AGENTS.md` standing duties in the digest were a second copy. When the digest
  goes to Claude Code (the hooks, or `elf autoread` inside a Claude Code session) and `CLAUDE.md`
  imports `AGENTS.md`, the section is replaced by a one-line note. Without a working import, or
  outside Claude Code, the section is included as before.
- **Release build**: the Apple silicon (`aarch64-apple-darwin`) build now runs on GitHub's
  `macos-15` runner. GitHub is retiring the `macos-14` runner, and the 2.27.2 release build was
  cancelled during one of its scheduled outages.

## [2.27.2] - 2026-10-31

Tagged, but the release build was cancelled, so 2.27.2 has no downloads. Its changes ship in
2.27.3 (listed above).

## [2.27.1] - 2026-10-25

### Fixed
- **Adopting an old ELF folder in place** (`.elf/` present but no `.elf/manifest.json`, where
  `elf update` refuses): `elf init` in that folder now keeps the existing `.elf/config.json` keys
  (`created` included) instead of rewriting the file, uses the preset, language and name already
  in it when `--preset`, `--lang` or a name is not given, and does not create `2_Log/S001_log.md`
  when the folder already has session records (previously a new S001 could duplicate an archived
  one).
- **Old rule copies in `0_Meta/`**: when the current rules are in `.elf/managed/`, `elf update`
  and `elf check files` now say the copies are not read and can be deleted after moving any
  project-specific edits into `ProjectRule.md` (previously they pointed to the v2.15.1 upgrade path,
  which applies only to the old layout).
- **Preset line**: `elf update` and `elf check files` show the preset with its lineage, e.g.
  `preset: minimal (research lineage)`, instead of the lineage alone (`preset: research`). A research
  project whose preset is unset or recorded as `research` is treated as `full`, and `elf update`
  records `full`.
- **`elf init --modules …`** records `"preset": "custom"` and the module list in `.elf/config.json`
  (previously `full` was recorded whatever the modules were).

## [2.27.0] - 2026-10-25

### Changed
- **`qa` is a regular preset** (no longer experimental). A qa project now has
  `0_Meta/ProjectRule.md`, a file you own (never touched by `elf update`) for project rules and
  egress relaxations; it overrides `AGENTS.md` on conflict. The qa `AGENTS.md` says so, and egress
  relaxations are declared there (otherwise decided case by case). The qa `README.md` template now
  names `AGENTS.md` as the canonical rules (`CLAUDE.md` is the loader pointer). Existing qa projects
  get the new `AGENTS.md` through `elf update`; `README.md` and `ProjectRule.md` are created only by
  `elf init`, so add `0_Meta/ProjectRule.md` by hand if you want one.
- **Tier name `seed` → `user`** in the manifests (files you own: `0_Meta/ProjectRule.md`,
  `README.md`, the registry). `elf check files` and `elf update` print `user:` lines. Existing
  project stamps with `seed` are still read.
- **`elf check logs` warns about unfilled trial templates**: a trial whose title is still
  `[작업 제목]`, or whose Phase 1 section (목표, 조건, 가설, 예상) still holds only the template text.
  Phase 2 sections are not checked (they stay as template text until Phase 2), and `Archive/` is
  exempt.

### Removed
- **The `general` preset**: `minimal` covers the same use. `elf init --preset general` is refused
  as an unknown preset. In an existing general project, `elf update` converts it to `minimal`
  (research lineage) and says so: the ELF-managed rule files take the research versions, your own
  files are untouched. Run `elf update --dry-run` first to see the conversion.

## [2.26.0] - 2026-10-25

### Changed
- **Command names without metaphors, and fewer commands in `--help`.** Old names keep working
  (hidden from help) unless listed under Removed.
  - **`elf check [setup|files|logs]`** replaces `elf doctor`, `elf status`, and `elf validate`.
    With no scope it runs all three and prints only problems: one summary line per scope, its
    issue and warning lines, and a total. `setup` = CLI version, install receipt, git and hooks,
    autoread, experimental features; `files` = managed files, the `.elf/` record, a leftover
    `.claudeignore`, language companions, overlays, the `CLAUDE.md` pointer, tsa; `logs` =
    session logs, registry, figure embeds, trial structure. Exit 4 on issues, 5 when the
    registry cannot be parsed. A scope that does not apply is skipped, so a folder that keeps
    `2_Log/` without `.elf/` still gets the logs checks. The old names keep their previous
    output and exit codes.
  - **`elf self update`** replaces `elf self-update` (`selfupdate` and `update --self` still work).
    `elf self` alone prints help.
  - **`elf tsa`** with no subcommand requests timestamp tokens (replaces `elf tsa stamp`);
    **`--all`** replaces `--backfill`, matching `elf tsa record --all`.
  - **`elf deprecate`** with no arguments lists deprecated content (`elf deprecate list` still works).
  - **`elf autoread`** with no arguments prints the digest as before and now also clears the pending
    reconstruction marker of the current Claude Code session (all markers outside Claude Code).
- **autoread banner per session**: the reminder banner after a context reconstruction now appears
  only in the session that was reconstructed, identified by `CLAUDE_CODE_SESSION_ID` (set by
  Claude Code for Bash commands and hooks). Other sessions in the same project no longer see it,
  and running `elf autoread` in one session no longer clears another session's pending digest.
  Without that variable the previous behavior applies.
  - **`elf init --preset`**: `experimental` → `exp`, `software` → `sw` (the old values are still
    accepted). A research preset is the module of the same name plus `paper`. The `--here` help
    text now says what it is for: initializing the current folder under a given name.
- **tsa hooks**: `elf update` now rewrites the ELF-owned pre-commit and post-commit hooks to the
  current commands (`elf tsa record`, `elf tsa`). Hooks written before 2.26 call commands that no
  longer exist and fail silently (the hooks never block a commit), so run `elf update` right after
  `elf self update` in projects that use tsa. When `elf update` replaces such hooks it prints the
  last manifest date and the number of commits after that day; if commits were made in between,
  run `elf tsa record --all` and `elf tsa --all`. `elf check files` warns about outdated or
  missing tsa hooks.
- The managed documents (AGENTS, LogConvention, EliRule, the `CLAUDE.md` pointer; KO and EN) refer
  to `elf check logs` and `elf check files`. The autoread digest shows `check logs:` counts.

### Removed
- `elf validate --strict`: figure-embed gaps and trial-structure findings are warnings.
- `elf autoread ack`: running `elf autoread` clears the pending marker.
- `elf tsa stamp`, `--backfill`, and `elf tsa record --staged` (staged files remain the default of
  `elf tsa record`). No aliases; see "tsa hooks" above.

## [2.25.0] - 2026-10-20

### Added
- **`elf deprecate purge <ID>` (experimental, off by default)**: `Deprecated/` is now a waiting
  area; purge removes a deprecated block or document for good. A block is deleted from the
  partial file and its move marker becomes `> **Deprecated** → purged (…)` (trial number kept,
  id never reused); a document is deleted and its registry Status becomes `Purged`, a closed
  state that `elf validate` accepts without a log file. `--restore` refuses purged items
  (recover from git history) and `list` reports purged markers. Enable it by adding
  `"experimental": ["deprecate_purge"]` to `.elf/config.json`; `elf doctor` lists enabled
  experimental features.

### Changed
- **Typography rule (EliRule §3 item 13, research and general, KO/EN)**: lists use commas
  (no middle dot `·`), multiplication is `×`, sub/superscripts use plain characters with
  `<sub>`/`<sup>`, and Greek letters come from the basic Greek block (`μ` U+03BC, not the
  micro sign). Exception: the ` · ` in `elf deprecate` marker lines is a machine field
  separator; LogConvention §6 says to exclude those lines from bulk substitutions.
- **Middle dot → comma across the distribution**: the managed documents (KO and EN), the
  README, the CLI reference, CLI messages and code comments now separate list items with
  commas. Bilingual CLI help strings use ` / `. The Handoff rule reads "use commas inside a
  part". `elf deprecate` review lines also recognize `S002, t02` style references.
- **Legacy wording removed**: the `## 다음 세션 후보` paragraph in LogConvention is reduced to
  the current behavior (the section is not used; existing logs keep it valid).

### Fixed
- **AGENTS.md standing duties**: in 2.24.0 the Deprecated line was appended to the end of the
  external-egress line without a line break, so it did not render as its own bullet. Fixed in
  the root and general templates (KO/EN) with a regression test.

### Removed
- **`sessionTemplate_v1.md` is no longer distributed** (`.elf/managed/templates/Archive/`).
  Existing copies are reported by `elf update` as obsolete and left in place.

## [2.24.0] - 2026-10-08

### Added
- **`elf deprecate`**: move all or part of a session log or planning document into
  `Deprecated/` (whole file: same name plus a YAML header, header `Status: Deprecated`,
  registry row updated; trial / section / marked block / line range: a block in
  `<name>.partial.md` plus a one-line move marker at the original position, IDs like
  `S012-D01`). `--restore` puts it back; `list` walks the `Deprecated/` folders and reports
  marker/block mismatches; `--dry-run` previews. Relative links in moved content are
  recomputed for the folder, so figures still render. A move that would introduce new
  trial-structure findings is refused; after a restore, validate and link checks for that
  document are printed as warnings. Items the command does not modify (Handoff, registry
  key finding, references in other documents, figures and output paths in the moved
  content) are printed as `review:` lines.
- **Deprecated convention**: `Deprecated/` sits next to `Wiki/` and `Archive/` in `2_Log/`
  and `1_Concept/12_Planning/`. Documents there may be read but are not a basis for current
  decisions; the user decides what to deprecate. Spec: LogConvention §6; one standing-duty
  line in AGENTS.md; README and CLI reference updated.
- **`elf validate`**: numbering and registry checks cover `2_Log/`, `Archive/`, and
  `Deprecated/`; registry Status `Deprecated` is a closed state; figure embeds in
  `Deprecated/S###_log.partial.md` count for that session.
- **Interpretation first line `예상 일치 정도: 일치 / 부분 일치 / 불일치` (prediction
  match)** in the trial template and LogConvention. `elf validate` still accepts the older
  `가설 적중 여부` line in existing logs.
- **`elf doctor`**: reports a root `.claudeignore` as Info: it has no effect in Claude Code,
  is no longer ELF-managed, and is safe to delete.
- `elf session close` also recomputes links that start with `Wiki/`, `Archive/`, or
  `Deprecated/` when the log moves to `Archive/`.

### Changed
- **Archive redefined**: `Archive/` holds closed, still-valid records and may be read by the
  agent. The "autonomous exploration ban / firewall" wording is removed from
  AI_PARA_Framework, AGENTS.md, LogConvention, EliRule, and the README. AI_PARA_Framework
  §1, §2, and §4 are rewritten around four locations: folder root (in progress), `Wiki/`,
  `Archive/`, `Deprecated/`.
- **Wording**: metaphors in the distributed documents (KO and EN), the README, the CLI
  reference, CLI messages, and code comments are replaced with direct terms (for example
  "fold" → "replace-style summary", "baseline seal" → "baseline record").
  `control plane` / `제어판` → `control area` / `제어 영역`; `건강검진` → `종합 점검`. The qa
  preset drops its warning icons, and `bundle_template.md` now points to `AGENTS.md §4`.

### Removed
- **`.claudeignore` is no longer distributed**: the template, the manifest entries, and the
  `.gitignore` managed-block line are removed (Claude Code does not read the file). Existing
  projects keep their copy; `elf doctor` reports it.

## [2.23.0] - 2026-10-03

### Added
- **Egress control rule (EliRule §2: external egress and publication control).** Project
  content leaves the project repository and the user's machine only on the user's explicit
  instruction for that specific act. Publishing tools that create public or shared links
  (e.g. claude.ai Artifact publish, Claude Docs, share links from external-service
  connectors) are off by default. The agent saves a local file instead and the user
  uploads it; a project may relax this only by declaring so in `ProjectRule.md`. Copying
  into private storage the user owns is allowed only on explicit instruction; transfers to
  the user's own machine (e.g. SendUserFile), local saving and local git are not controlled;
  model inference itself and opted-in tool behavior (e.g. `elf tsa`) are explicitly out of
  scope. Added as research §2.9 / general §2.6 (KO + EN), plus a standing-duty line in
  `AGENTS.md` for all three presets (in the `qa` preset, which has no `ProjectRule.md`, relaxation is a per-case user decision). Rules only. No technical blocking. `elf update`
  delivers the new text to existing projects.

## [2.22.0] - 2026-09-07

### Changed
- **New session logs no longer carry a placeholder `t01` stub.** `elf session new` and the
  `S001` log created by `elf init` now hold the header (and the rule comment) only; add the
  first trial with `elf trial new`, which numbers it **t01**. Previously the template's
  built-in stub made `elf trial new` start at t02 and left a placeholder t01 to delete by
  hand. Both commands now print a `next:` hint pointing at `elf trial new`. `elf update`
  refreshes the template in existing projects; logs already written are unaffected.

## [2.21.0] - 2026-09-04

### Removed
- **Token-economy rule removed (retroactive).** EliRule §3 no longer contains the
  "토큰 최소화 및 압축 (Token Economy)" rule (old #8). Removed from the research and
  `general` presets and their English companions, with the remaining rules renumbered
  (old 9–13 → 8–12). LogConvention's log-writing rule now asks for nominal endings only,
  dropping the token-minimization rationale and the word-centered-bullet mandate.
  Retroactive: existing projects pick the updated rule files up via `elf update`;
  logs already written need no rewrite.

## [2.20.0] - 2026-08-22

### Changed
- **Next-session section turned off.** New session logs no longer include the `## 다음 세션 후보` (next-session hypothesis) section, and `elf session close` no longer refuses when it is missing (`--force` is still accepted and has no effect). Record follow-ups in the header `Handoff`, the registry key finding, or a planning document instead.

### Added
- The previous session template is preserved as `.elf/managed/templates/Archive/sessionTemplate_v1.md` for backward compatibility; existing logs that contain the section stay valid and `elf trial new` still inserts new trials before it.

## [2.19.0] - 2026-07-16

Promotes the 2.19.0-beta autoread feature to stable, adding a full-text layer on top
of the digest: field use showed that receiving the digest alone does not reliably get
an agent to re-open the full rule documents it summarizes.

### Added
- **`autoread_fulltext`: declared canonical rules injected in full.** Projects can list
  root-relative paths (e.g. their log convention) in the `autoread_fulltext` array in
  `.elf/config.json`; after a context reconstruction the digest then carries those files
  verbatim, so the rules the digest merely summarizes are deterministically back in
  context. Opt-in: with nothing declared, behavior stays digest-only. What to declare is
  the project's call. The CLI never guesses relevance. Safety: paths that escape the
  project tree are refused, each file is capped (24k chars, truncated with a notice),
  and a missing or unsafe declaration degrades to a one-line note (fail-open, as with
  all hook paths). `elf autoread status` shows each declaration (ok/missing/unsafe) and
  `elf doctor` warns about declarations that point nowhere. The switch (`autoread`) and
  the list are separate keys, so enable/disable round-trips never touch the list.
- **Imperative closing instruction in the digest.** The injected text now ends with an
  explicit directive. Apply the included full texts (never act on the compact summary
  alone), or, when nothing is declared, read the task-relevant canonical rules under
  `0_Meta/` in full before the first substantive action.

### Changed
- **AGENTS templates: the "after a context rebuild" standing duty now includes
  rule-state recovery**: re-read the task-relevant canonical rules in full (auto-included
  in the digest when declared via `autoread_fulltext`) in addition to the existing
  Handoff re-read and `elf validate` check.

## [2.19.0-beta] - 2026-07-16

Pre-release for field validation of the new autoread feature. `releases/latest`
(the installer one-liner and `elf self-update`) never picks pre-releases, so regular
installs are unaffected. Install this tag explicitly to try it.

### Added
- **`elf autoread`: governance re-injection after context reconstruction (default-on).**
  When an AI coding session's context is compacted (or resumed/cleared), the summary the
  agent continues from is a lossy digest. Project rules quietly drift out of view. With
  Claude Code, elf now detects the reconstruction (a `SessionStart` hook records a
  per-session marker; nothing is injected at that point) and injects a governance digest
  on the next prompt (`UserPromptSubmit` hook): the standing-duties section of AGENTS.md,
  active session headers (Handoff, truncated), and current `elf validate` counts. Until
  that prompt arrives, every `elf` command prints a one-line reminder banner as a fallback
  channel. Hook paths are strictly fail-open: any internal error exits 0 with no output
  and never blocks the session.
- **Per-project switch, on by default.** The `autoread` key in `.elf/config.json` defaults
  to on when absent; `elf autoread enable`/`disable` writes it explicitly (disable leaves
  the hook entries in place but makes them no-ops). `elf autoread` with no arguments
  prints the digest manually (works in any harness); `status` and `ack` are included.
  Hooks live in `.claude/settings.json` as two thin entries. The logic stays in the
  binary. `elf init` and `elf update` keep the entries present (the file is untracked;
  `elf update` restores it after a fresh clone), the merge preserves everything else in
  the file, and `elf doctor` reports the state.
- The managed block of `.gitignore` now excludes `.elf/runtime/` (session-scoped markers).

### Known caveat (beta)
- Do not run the installed hooks with an elf binary older than 2.19: pre-2.19 binaries
  exit with code 2 on the new subcommand, which Claude Code treats as a blocking hook
  error on prompt submission. Normal installs and updates are unaffected. Only avoid
  downgrading elf after hooks are installed.

## [2.18.3] - 2026-07-15

### Added
- **One writer per session (multi-agent rule).** EliRule gains a session-ownership section
  (research §2.8, general §2.5; KO + EN): every session log has exactly one writer. An
  agent or a person. Concurrent writers silently overwrite each other in trial insertion
  and header Handoff updates, so parallel work means one session per agent, with
  relationships recorded in the header `관련:` (related) field rather than in session
  numbers. Other agents' logs are read-only; consolidation happens in a single-writer
  session. Run `elf update` to receive the new rule text.
- **`elf validate` now flags malformed session log names.** A file named like
  `S201-a_log.md` (any `*_log.md` that is not plain `S###`) used to be silently ignored by
  every scan (invisible to the registry, numbering, and validation). It is now reported as
  an issue in both `2_Log/` and `2_Log/Archive/`.

### Fixed
- **Concurrent `elf session new` no longer loses sessions or registry rows.** Two agents
  running `session new` at the same moment could compute the same number, silently
  overwrite each other's log file, and drop a registry row (the registry was rewritten
  whole). Numbers are now allocated atomically (creating the log file with an exclusive
  create is the reservation, retrying on collision) and registry rows are appended
  instead of rewritten. Verified with 8 threads starting simultaneously: all unique
  numbers, no lost rows.

## [2.18.2] - 2026-07-15

### Fixed
- **`elf session new` no longer aborts on a damaged registry.** Previously, if the session
  registry had a malformed row or a git merge-conflict marker, `session new` stopped with an
  escalation even though the session log files were intact, a problem when several agents run
  in parallel and the registry is momentarily broken. Session numbers are now taken from the
  log-file index (`S###_log.md`) as the source of truth; a broken registry only produces a
  warning ("run `elf validate` to repair") and the new row is appended as text, so nothing is
  lost. `session close` and `elf validate` still require a well-formed registry. Closing or
  diagnosing against a broken registry would spread the damage.

## [2.18.1] - 2026-07-15

### Fixed
- **`elf tsa record` silently skipped files with non-ASCII paths.** With git's default
  `core.quotepath=true`, paths containing non-ASCII characters (Korean, CJK, accented
  Latin, …) are octal-escaped and quoted in `git ls-files`/`diff` output. The parser took
  the quoted string literally, so the read failed and the file was dropped from the manifest
  **with no warning**: a silent integrity gap (the tool looked like it recorded everything).
  Fixed by disabling path quoting on all git calls and reading `record` output NUL-delimited
  (`-z`), which also makes spaces and newlines in filenames safe. **If you enabled `elf tsa`
  before this release, run `elf tsa record --all` once** to capture any files that were
  previously skipped.

## [2.18.0] - 2026-07-15

### Added
- **`elf tsa`: opt-in research-record timestamping.** Once enabled, every commit's file
  hashes are appended to a daily manifest (`0_Meta/tsa/`, pre-commit hook), and the day's
  first commit requests an RFC 3161 timestamp token from a TSA (post-commit hook, saved
  next to the manifest). Verifiable proof that this exact content existed by that day.
  Off by default; nothing runs until `elf tsa enable`.
  - `enable` is idempotent and **non-destructive**: an existing foreign hook is left
    untouched (the exact line to add is printed instead), and it finishes with a baseline
    seal of all tracked files. Retroactive proof of the past is impossible by design, so
    the baseline anchors "existed by the day I enabled".
  - `disable` removes only elf-owned hooks and **never deletes evidence** under
    `0_Meta/tsa/`: re-enabling resumes on top of it.
  - `record --staged|--all`, `stamp [--backfill]` (catches up after offline days),
    `verify <file>` (existence history of the exact content), `verify --date <D>`
    (manifest↔token check + the `openssl ts -verify` command for full signature-chain
    verification). Hooks never block a commit; stamping runs in the background.
  - Privacy: the only bytes that ever leave your machine are one 32-byte manifest digest
    per day. No file contents, no file names. Default TSA is DigiCert's free public
    endpoint (no account; override with `"tsaUrl"` in `.elf/config.json`). Requests are
    built in pure Rust. `openssl` is only needed for the rare full chain verification.
  - GPG commit signing (the optional authorship layer) stays git-owned; `elf tsa enable`
    and `elf doctor` print how to turn it on.
- `elf status` shows a tsa summary line and `elf doctor` gains tsa checks when the
  feature is enabled (both stay silent otherwise). See CLI.md for the full reference.

## [2.17.2] - 2026-07-14

### Changed
- **LLMcliche: `provenance` is now excluded outright.** The §4 data-lineage exception
  introduced in 2.17.1 is removed: use *source/origin* or a concrete term such as
  *data lineage* in every context, including data-lineage writing. The §1 entry now says
  "no exception". meta and general presets, plus the EN companion. Run `elf update`.

## [2.17.1] - 2026-07-14

### Added
- **LLMcliche: three cliché nouns added.** The §1 list gains `provenance` (inflated
  nominalization of "source": use *source/origin*; the data-lineage standard use (data
  provenance, W3C PROV, reproducibility records) stays allowed via a matching §4
  exception), `dossier` (non-academic elevation of a compilation: use *record/summary*),
  and `caveat` (cliché hedging noun: use *limitation/note*), with a before/after example.
  Promoted from a project overlay (`0_Meta/LLMcliche.project.md`). The first field use of
  the overlay-to-core promotion path. meta and general presets, plus the EN companion. Run
  `elf update`.

### Fixed
- The LogConvention initiator rule itself used `provenance`. Reworded in all four
  deployed variants (research/general × KO/EN) so the canon does not use a listed word.

## [2.17.0] - 2026-07-13

### Added
- **Figure-embed discipline is now injected at the point of action.** A standing rule in
  the loaded context guarantees presence, not activation at the right moment. So the rule
  now travels with the workflow:
  - `elf trial new` output reminds you to list expected figures in Phase 1 and embed each
    one into `### 관찰 (Observation)` the moment it is created (sub-agent outputs included).
  - `elf session close` runs `elf validate` automatically before archiving and reports the
    findings **scoped to the session being closed** (missing embeds, trial-structure
    warnings). Non-blocking, but it is the last check before the log leaves the
    active-structure scope by moving to `Archive/`.
- **Convention updates** (research preset unless noted):
  - **Pre-register expected outputs**: a figure-producing trial lists its expected figures/
    tables in the Phase-1 `### 예상 (Prediction)` section. Each item is an
    embed-on-creation target, and "draw everything, tidy up later" batching is prohibited
    (deferred batches get lost on interruption or a context rebuild).
  - **Sub-agent figures**: figures produced by a delegated worker must be embedded by the
    **main** agent at retrieval. Delegation does not waive the embed duty.
  - **Point-of-action reminder hook**: a harness-agnostic principle with a Claude Code
    PostToolUse example. When your agent runtime provides tool hooks, install one that
    reminds you to embed right after a plot lands in `6_Exp/64_Viz/`.
  - The session-close checklists now include a validate step ("before close is the last
    verification point"), and the context-rebuild step says to run `elf validate` to
    surface unfinished items (both presets).

## [2.16.2] - 2026-07-13

### Fixed
- **`elf update` / `elf status` now respect the project's preset.** On `qa` and `general`
  projects both commands planned against the *research* template set: `elf status`
  mis-reported unedited files (e.g. `AGENTS.md`) as `outdated` and research-only rules as
  `missing`, and running `elf update` would then replace those files with their research
  versions, create the research rule set, and re-stamp the project as a research project
  (silently losing its type). Both commands now resolve the preset first and plan against the
  matching template set. (User edits were never at risk because they are conflict-protected.
  Unedited managed files were not.)
- `elf init --preset qa` ended with `next: open 0_Meta/ProjectRule.md`, which does not exist
  in a qa project. The hint now points at `README.md`.

### Added
- **Preset identity is persistent now.** `elf init` records a `"preset"` field in
  `.elf/config.json`; `elf update` and `elf status` read it and print a `preset:` line.
  Projects initialized with an older CLI have no such field. The preset is inferred from the
  project's own stamp (`.elf/manifest.json`) and recorded on the first non-dry-run
  `elf update`, so existing projects need no manual migration. If `config.json` and the stamp
  ever contradict each other, `elf update` refuses to touch the project until the field is
  fixed; `elf status` warns and diagnoses by the stamp.

## [2.16.1] - 2026-07-09

### Changed
- **Documentation-only release.** The README and `CLI.md` now carry a standing
  "Upgrading a project created before v2.15" section. The two-step path via v2.15.1
  (install v2.15.1 → `elf update` → `elf migrate` → return to the latest CLI). So the
  guidance is visible on the repository page itself, not only in the 2.16.0 release
  notes and the `elf update` leftover warning. No functional changes to the CLI; the
  binaries are identical to 2.16.0 apart from the version string.

## [2.16.0] - 2026-07-09

### Added
- **`elf update` warns about pre-2.15 leftovers**: when legacy rule files are still
  present in `0_Meta/` (e.g. `0_Meta/EliRule.md`), the update output includes a warning
  that names them and prints the two-step upgrade path below. Detection and guidance
  only. The leftover files are never touched.

### Removed
- **Legacy layout support (breaking).** The pre-2.15 layout (rules in `0_Meta/`, stubs
  in a root `templates/`) is no longer read or updated. The `elf migrate` command and
  the layout notes in `elf update` / `elf status` / `elf doctor` output are gone with it;
  the `.elf/managed/` layout is now the only layout.
  **Upgrading a pre-2.15 project**: do **not** run this version's `elf update` on it
  directly. Nothing would be lost, but the rules would be deployed a second time under
  `.elf/managed/` while the old copies remain in place as unmanaged leftovers. Instead,
  take the two-step path: install **v2.15.1** from the Releases page → `elf update` →
  `elf migrate` → then update the CLI to the latest version.
- **Bootstrap generator scripts** (`ELF_generator.ps1` / `ELF_generator.sh`). They
  scaffolded the legacy layout and duplicated what `elf init` does; the self-contained
  CLI is the single supported path. An obsolete runtime proof-of-concept folder was
  removed alongside.

### Fixed
- Newly scaffolded projects' `README.md` / `ProjectRule.md`, the repository README, and
  `CLI.md` now consistently point to the `.elf/managed/` rule paths. Several references
  still named the pre-2.15 locations, which do not exist in newly created projects.

## [2.15.1] - 2026-07-09

### Changed
- **`elf update` / `elf status` now state the layout**: on a legacy-layout project every
  run (including `--dry-run` and runs with nothing to change) ends with a one-line `layout: legacy` note:
  the layout is kept as intended, and relocation to `.elf/managed/` is opt-in (`elf migrate`,
  preview with `--dry-run`). It is a note, not a warning. The legacy layout stays fully
  supported and the line never affects `--check` gates; it disappears once you migrate.
  Added after real-use confusion where an up-to-date project gave no hint that the
  missing `.elf/managed/` was intentional.

## [2.15.0] - 2026-07-07

### Added
- **Project overlays for data files**: customize `LLMcliche.md` / `highIFjournals.md`
  without editing the managed base: write a user-owned `0_Meta/<name>.project.md`;
  effective rules = base ⊕ overlay. `## 추가 (add)` / `## 제외 (remove)` (per entry,
  each removal states a reason) / `## 재정의 (override)`. `elf update` never touches
  overlays, so data customization no longer round-trips through `.elf-new` merges.
  `elf doctor` reports active overlays, removal entries missing a reason, and overlays
  without an overlayable base. Spec: EliRule §2.7.
- **Managed payload relocated to `.elf/managed/` + new `elf migrate`**: ownership is
  now visible in the layout: `.elf/managed/` holds the framework rule payload (rules,
  EN companions, log-format stubs) and `0_Meta/` is purely yours (`ProjectRule.md`,
  overlays, anything else: `elf update` never writes there). New projects scaffold
  this layout by default. **Existing projects keep working on the old paths
  indefinitely**: relocate only when you choose, with the opt-in `elf migrate`:
  plans every move first, refuses on conflicts or uncommitted tracked changes, moves
  pending `.elf-new` siblings along, reports (never rewrites) old-path references in
  your notes, supports `--dry-run`, and is idempotent.

### Changed
- The root `templates/` folder is no longer scaffolded or managed. The canonical
  stubs live in `.elf/managed/templates/`; the root folder is yours for project
  templates.
- `AGENTS.md`, `EliRule.md`, `LogConvention.md`, and the session template now point
  to the `.elf/managed/` paths (with a legacy-layout note), and `CLI.md` documents
  `elf migrate`.

Run `elf update` (keeps your current layout), then `elf migrate` when ready.

## [2.14.0] - 2026-07-07

### Changed
- **LogConvention: the header `Handoff` is a replace-style snapshot (fold).** The field
  is now specified as three parts: `currently valid conclusion (the fold of what
  accumulated); pending; references (where the synthesis lives)`, rewritten as a whole on
  each update. Do not accumulate history or completed timelines. The session overview
  belongs to the registry key finding (same fold principle), details to the trial bodies.
  The session-close checklist gains "clean the Handoff" and "rewrite the key finding as
  the final conclusion", and `elf trial new` prints a one-line reminder of the fold style.
  Research + general presets, EN companions. Run `elf update`.
- **`elf session close`: pending-handoff warning.** Closing a session whose `Handoff`
  still lists pending items prints a **non-blocking** warning quoting the leftovers
  (resolve them or carry them into the next-session section); a note after closing
  reminds you to rewrite the registry key finding as the session's final conclusion.
  Part boundaries are anchored as a semicolon **immediately followed by a label**
  (`미완료`/`pending`, `참조`/`refs`), so a semicolon or a label word inside the state
  text cannot confuse the warning; logs without labeled boundaries are left alone
  (no format enforcement). Semicolons are reserved for part boundaries. Use `·`/`,`
  inside a part.
- **`elf update`: smarter dirty-tree warning.** The warning now fires only when
  **tracked** files have uncommitted changes, and explains the actual risk: "your
  uncommitted changes and this update's changes would mix in one tree, so the update
  alone could not be rolled back cleanly". Untracked-only working trees no longer warn
  (the update remains cleanly revertible); a repository with no commits yet gets a
  dedicated warning instead: there is no baseline to roll back to, so commit first.

## [2.13.0] - 2026-07-06

### Added
- **`AGENTS.md` agent entry file (all presets)**: every project now ships a root
  `AGENTS.md`: a governance digest (logging duties, `elf trial new`, canon-over-precedent,
  re-read the Handoff after a context rebuild, customization pointers) that vendor-neutral
  coding agents load, plus a `CLAUDE.md` loader pointer (`@AGENTS.md`) for Claude Code.
  `CLAUDE.md` uses a new **pointer tier**: created if missing, **never modified if
  present**: an existing hand-written `CLAUDE.md` stays untouched (no `.elf-new` either);
  `elf doctor` checks the link. The `qa` preset's operational rules move from `CLAUDE.md`
  into `AGENTS.md` (an unedited `CLAUDE.md` converts to the pointer automatically on
  `elf update`). English companions (`AGENTS.en.md`) deploy for `--lang en-*` projects.
  Run `elf update`.
- **`elf trial new [title]`**: appends the current canonical trial stub to the active
  session log: auto-numbered `t##`, `S###` paths substituted, header `Modified` refreshed,
  inserted before the next-session section (`--session S###` when several are open). Keeps
  the imitation target canonical, so a drifted precedent never propagates.
- **`elf validate`: trial structure checks.** Active logs are checked for non-canonical
  `###` headings, section order, the `가설 적중 여부` first line of `### 해석`, and missing
  Phase-1 sections when `### 관찰` exists. Warnings by default (promoted to issues with
  `--strict`); archived logs are skipped. The convention applies to new writing, not
  backfill.
- **`elf doctor`: agent-entry check.** Warns when `CLAUDE.md` lacks the `@AGENTS.md`
  line (Claude Code would not load the rules), and flags heavy extra content in the
  pointer and pending `AGENTS.md.elf-new` / `CLAUDE.md.elf-new` files.

### Changed
- **LogConvention: canon over precedent.** Past session/trial logs are reference, not
  the norm: follow the canonical templates, do not imitate a drifted precedent (report it),
  and prefer `elf trial new` for new trials. The session template now carries a two-line
  reminder comment (canonical sources + how to add trials + re-read the Handoff after a
  context rebuild). Research + general presets, EN companions. Run `elf update`.
- **`.gitignore` template: `CLAUDE.md` no longer ignored.** The pointer is project
  infrastructure (it must survive a clone so agents load `AGENTS.md`), not personal AI
  config. Unedited managed blocks pick this up on `elf update`.
- **LLMcliche: 7 clichés added.** Verbs `constitute` / `intensify` / `tie (A to B)`,
  nouns `readout` / `X family`, connector `Nonetheless`, phrase `"in parallel (with)"`,
  with precise-use exceptions (§4) and a before/after example (from a Mastication
  manuscript-editing proposal). Run `elf update`.

## [2.12.1] - 2026-07-02

### Changed
- **LLMcliche: `verdict` added.** The §1 cliché-noun list gains `verdict` (elevates an
  evaluation or check result into courtroom register: use *result* / *pass-fail*), with a
  matching before/after example. meta and general presets, plus the EN companion. Run
  `elf update`.

## [2.12.0] - 2026-06-29

### Added
- **Source-reliability rule in governance**: `EliRule.md` gains a Source Reliability rule:
  do not cite namu.wiki or other anonymous/collectively-edited wikis, or unattributed
  blogs/community posts, as sources; cross-check against reliable sources (institutions,
  academic societies, governments, primary/official materials) and cite those; set
  `blocked_domains: ["namu.wiki"]` in WebSearch; and list verified sources under `## 출처`
  (or `## Sources`) for any web-grounded answer or document. Applies to research and
  `general` projects (and the `qa` preset via its new §7). Run `elf update`.
- **More high-IF journal domains**: `highIFjournals.md` adds `pubs.rsc.org` (Lab on a Chip,
  Chemical Science, Chem Soc Rev, …), `link.springer.com` / `*.springeropen.com` (eLight,
  PhotoniX, Nano-Micro Letters), `iopscience.iop.org`, and `journals.aps.org` (Reviews of
  Modern Physics, Physical Review X). Run `elf update` (research projects).
- **`qa` preset: behavior rules & rolling capture.** The `qa` preset `CLAUDE.md` gains a
  §7 (source reliability, no-emoji, tone, language, persona, proactive capture) and a
  rolling-capture protocol (per-turn thread classification, turn-1 deferral, roll-forward).
  `qa` stays experimental.

### Changed
- **`qa` bundle: `# 내 생각` moved.** The reflection section now sits after `# 교훈`
  (was at the top), so the on-read order matches the writing order.

### Fixed
- **LLMcliche: `alleviate` restored.** The cliché verb `alleviate`, missing from the §1
  verb list, is restored. Run `elf update`.

## [2.11.0] - 2026-06-29

### New
- **Optional `### 배경 (Background)` section in trial logs**: research and `general`
  projects can add a `### 배경 (Background)` section above `### 목표 (Goal)` in a trial to
  preserve the *thinking flow* behind it (entry intent, **initiator**, a rejected entry
  path) without duplicating the verbatim query. The session transcript already keeps the
  raw query. It is **conditional** (only when context exceeds the goal, e.g. synthesizing a
  prior session; ordinary trials let the goal absorb it), kept light (1-2 lines), and never
  enforced by `elf validate`. Run `elf update`.

### Changed
- **LogConvention: initiator & rejected-alternative placement.** Trials name the
  **initiator** of a task/pivot in one word (user-raised / AI-originated), and rejected
  alternatives have a defined home by timing (entry → `### 배경`, scope → `### 조건`,
  result-based → `### 해석`·`### 교훈`). Applies to both research and `general` presets
  (plus English companions). Run `elf update`.

## [2.10.0] - 2026-06-26

### New
- **`elf init` in place**: running `elf init` with **no name now initializes the current
  folder in place** (like `git init`); `elf init <name>` still creates a fresh `./<name>/`
  subfolder. In place, ELF is added to an existing folder **without overwriting anything**:
  missing ELF files are created, your files are kept, and a colliding ELF-managed file is
  written alongside as `<file>.elf-new` (your `.gitignore`, `README`, etc. are never
  clobbered; user-owned seed files are skipped). A non-empty folder gets one confirmation
  echoing the path; an already-initialized project is refused (use `elf update`). New flags:
  `--here`, `--yes`, `--dry-run`, `--force`. See `CLI.md`.

### Changed
- **`elf init` defaults to the current folder**: the no-name form used to error (a name was
  required); it now initializes in place. `elf init <name>` is unchanged, so existing usage
  stays backward-compatible.

## [2.9.1] - 2026-06-24

### Fixed
- **English companions: section names now glossed.** In the `LogConvention.en.md` companions,
  bare Korean section tokens referenced in prose (`### 가설`, `### 관찰`, etc.) now carry their
  English gloss (`### 가설 (Hypothesis)`, …), matching the actual bilingual log headers, so the
  English companion reads without untranslated Korean. Run `elf update` (English projects).

## [2.9.0] - 2026-06-24

### New
- **English companion docs (experimental)**: `elf init <name> --lang en-US` now also deploys
  *informative English companions* of the governance docs (`0_Meta/EliRule.en.md`,
  `LogConvention.en.md`, etc.) for human reading. The operative rules stay Korean (`*.md`) and
  the AI agent always operates from them, so project behavior is identical across languages;
  companions are marked `NOT OPERATIVE`. The user-owned `README.md` and `ProjectRule.md` are
  scaffolded in English. `elf update` keeps companions in sync; `elf doctor` reports i18n
  status. English only for now. Other languages fall back to Korean. Korean projects are
  unchanged. See `CLI.md`.

### Changed
- **EliRule / AI_PARA_Framework**: a companion-firewall rule (English `*.en.md` files are
  informative, not operative: the AI operates from `*.md`; customize via `ProjectRule.md`) and
  a note that the Korean sentence-ending rule does not apply to English output. Run
  `elf update`.

## [2.8.0] - 2026-06-23

### New
- **`general` preset (experimental)**: `elf init <name> --preset general` scaffolds a
  *goal-oriented, non-research* project (building a tool, preparing a grant
  proposal, a focused learning project) instead of the research layout. It keeps the
  session/trial logging spine but drops the academic parts (experiments, paper,
  literature). See `elf-cli/CLI.md`.

### Changed
- **`--lang` takes a BCP-47 tag**: the default is now `ko-KR` (was `한국어`); the
  no-install generator lists languages as `code (native)`, e.g. `ko-KR (한국어)`.
- **Logging convention: "trial" wording, spelled-out SOP, English labels.** Logs use
  "trial" (not "ticket") throughout; the trial/session procedures are written out as a
  Standard Operating Procedure; section labels carry English glosses
  (목표(Goal) / 조건(Conditions) / 교훈(Lessons) / 생성 파일(Files)). Run `elf update`.
- **EliRule: two governance rules.** A *traceability* principle (record meaningful
  work/changes/decisions in the session log) and an *LLM cliché ban* (avoid
  LLM-characteristic filler in English writing, with a non-binding reference list in the
  new `0_Meta/LLMcliche.md`). Run `elf update` for the new `EliRule.md`.

## [2.7.3] - 2026-06-20

### Changed
- **Wording: "archetype" → "project type".** The `qa` preset is described as a
  *project type* (instead of "archetype") in the CLI reference and the qa project's
  `CLAUDE.md`, for clarity. Run `elf update` in qa projects for the new `CLAUDE.md`.

## [2.7.2] - 2026-06-18

### Changed
- **Logging convention: no-metaphor rule sharpened.** The "no metaphor" rule now
  lists concrete examples of common LLM metaphors to avoid (lens / navigate /
  deep dive / journey) and points to plain terms instead. Run `elf update` for the
  new `EliRule.md`.

## [2.7.1] - 2026-06-16

### Changed
- **Logging convention: abbreviations.** Define an abbreviation on first use
  (`AR (asymmetry ratio)`) and give an abbreviation legend per trial, so a single
  trial stays self-readable. Run `elf update` for the new `EliRule.md`.

## [2.7.0] - 2026-06-16

### New
- **`qa` preset (experimental)**: `elf init <name> --preset qa` scaffolds a
  *question-archive* project (Q&A "bundles") instead of the research layout.
  Add `--categories a,b,c` to pre-create category folders (default: none,
  created on demand). See `elf-cli/CLI.md`.

## [2.6.2] - 2026-06-15

### Changed
- **Trial-and-error trigger sharpened**: any change to a working figure's
  appearance (color/axes/font/params) becomes its own delta-trial (even once);
  only non-appearance fixes / pre-working debugging stay in a `### 시행착오` table.
  Run `elf update` for the new `LogConvention.md`.

## [2.6.1] - 2026-06-15

### Changed
- **Logging convention: trial-and-error as base-delta trials.** When iteratively
  improving a plot/analysis, expand each attempt as its own trial and keep every
  script/figure version (reproducible, no survivorship bias). Run `elf update` for
  the new `LogConvention.md`.

## [2.6.0] - 2026-06-14

### New
- **`elf validate` flags missing figure embeds**: a figure in `6_Exp/64_Viz/S###/`
  that isn't inline-embedded in its session log is reported (a table path is not an
  embed). Warning by default; `--strict` makes it a gating issue. Exclude with
  `<!-- noembed: file.png -->`.

### Changed
- LogConvention: embed figures inline in the same turn they're generated.

## [2.5.0] - 2026-06-14

### Changed (heads-up)
- **`0_Meta/AI_Sync.md` deprecated**: new `elf init` no longer creates it; AI-handoff
  moves to the session log's `Handoff` field + `Session_Registry.tsv`. Existing files
  in your projects are left untouched (`elf update` won't delete them).

## [2.4.5] - 2026-06-14

### Changed
- **Bilingual CLI help**: `elf --help` now shows `한국어 · English`.
- The no-install generator also writes `.elf/manifest.json`, so generated projects
  are recognized by `elf update`/`status`/`doctor`.

## [2.4.4] - 2026-06-13

### Fixed
- `elf session close` now fixes a log's relative cross-references (`](../…)`) for its
  new archive depth.

## [2.4.3] - 2026-06-13

### New
- **`elf session close [S###]`**: close a session (Status → Complete, move to
  `2_Log/Archive/`, update the registry).
- **`elf validate [--check]`**: check session/registry/log consistency (read-only;
  `--check` exits 4 for CI).
- **`elf gallery`**: build a per-session figure index (`_gallery.md`) from `6_Exp/64_Viz/`.
- **`elf doctor`**: environment + project health check (read-only).

## [2.4.2] - 2026-06-12

### New
- **`elf self-update`**: update the `elf` binary in place.
- **`elf session new <title>`**: create + register the next session log.
- **`elf session fix-headers`**: retrofit session-header line breaks (idempotent).
- Projects now receive a `.editorconfig` (LF / UTF-8) and a CLI reference (`CLI.md`).

### Fixed
- Cleaner `--help` (internal labels removed); embed/data errors fail gracefully
  instead of panicking.

## [2.4.1] - 2026-06-12

### Fixed
- `elf init` no longer panics on a missing embedded template (affected the v2.4.0
  binary). Use v2.4.1+.

## [2.4.0] - 2026-06-12

### New
- First Rust **`elf` CLI**: `elf init` (scaffold a project; `--preset`/`--modules`/`--lang`),
  `elf update` (refresh ELF-managed files; `--dry-run`/`--force`), `elf status`
  (drift check; `--check` for CI). Single static binary, no Node/npm.
- Prebuilt installers for Windows/macOS/Linux (x64/arm64).
