//! `skill …`: install and update the GPUtw Skill in project folders.

use super::keys::extra_argument;
use super::{parse, Context, Exit, Failure, Parsed, Report};
use crate::skill::bundle::Bundle;
use crate::skill::engine::{
    CopyReport, CopyResult, ProjectReport, ProjectStatus, SkillError, SkillService,
};
use crate::skill::layout::{labels, parse_agents, Agent};
use crate::skill::plan::{Action, Force};
use crate::text::{fill, t};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{self, Path, PathBuf};

pub fn run(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let Some((command, rest)) = args.split_first() else {
        return Err(Failure::usage(t().cli_usage));
    };
    match command.as_str() {
        "install" => install(rest, cx),
        "update" => update(rest, cx),
        "status" => status(rest, cx),
        "diff" => diff(rest, cx),
        "pin" => pin(rest, cx, true),
        "unpin" => pin(rest, cx, false),
        "list" => list(rest, cx),
        _ => Err(Failure::usage(t().cli_usage)),
    }
}

/// `--force` paths as `skill status` prints them; backslashes and a leading `.\` are accepted.
pub fn normalize_file(text: &str) -> String {
    let slashes = text.replace('\\', "/");
    slashes.trim_start_matches("./").to_owned()
}

fn bundle(cx: &Context) -> Result<Bundle, Failure> {
    (cx.skill_bundle)().map_err(|error| {
        Failure::error(
            "bundle",
            fill(
                t().skill_bundle_unavailable,
                &[("error", &error.to_string())],
            ),
        )
    })
}

fn failure(error: SkillError) -> Failure {
    let code = failure_code(&error);
    let exit = match code {
        "not-found" => Exit::NotFound,
        "usage" => Exit::Usage,
        _ => Exit::Error,
    };
    Failure {
        exit,
        code,
        message: error.to_string(),
    }
}

fn folder(text: &str) -> Result<PathBuf, Failure> {
    path::absolute(text).map_err(Failure::io)
}

fn one_project(parsed: &Parsed) -> Result<PathBuf, Failure> {
    match parsed.positional.as_slice() {
        [project] => folder(project),
        [] => Err(Failure::usage(t().cli_missing_project)),
        [_, extra, ..] => Err(extra_argument(extra)),
    }
}

fn shown(path: &Path) -> String {
    path.display().to_string()
}

fn agent_ids(agents: &[Agent]) -> Vec<&'static str> {
    agents.iter().map(|agent| agent.as_str()).collect()
}

fn copy_json(copy: &CopyReport) -> Value {
    json!({
        "dir": copy.kind.dir(),
        "agents": agent_ids(&copy.agents),
        "result": copy.result.as_str(),
        "installed": copy.files(&[Action::Install, Action::Adopt]),
        "updated": copy.files(&[Action::Update, Action::Overwrite]),
        "removed": copy.files(&[Action::Remove, Action::ForceRemove]),
        "kept": copy.files(&[Action::KeepChanged, Action::KeepRemoved, Action::KeepUnmanaged]),
        "deleted": copy.files(&[Action::KeepDeleted]),
    })
}

fn project_json(report: &ProjectReport) -> Value {
    let copies: Vec<Value> = report.copies.iter().map(copy_json).collect();
    json!({
        "project": shown(&report.path),
        "version": report.version,
        "copies": copies,
    })
}

fn with_kept(mut result: Report, report: &ProjectReport) -> Report {
    let text = t();
    let kept = report.kept();
    if !kept.is_empty() {
        result = result.warn(format!("{}\n  {}", text.cli_skill_kept, kept.join("\n  ")));
    }
    let deleted = report.deleted();
    if !deleted.is_empty() {
        result = result.warn(format!(
            "{}\n  {}",
            text.cli_skill_deleted,
            deleted.join("\n  ")
        ));
    }
    result
}

fn install(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &["--agent"], &[])?;
    let project = one_project(&parsed)?;
    let agents = match parsed.value("--agent") {
        Some(text) => parse_agents(text).ok_or_else(|| Failure::usage(t().cli_bad_agents))?,
        None => Agent::ALL.to_vec(),
    };
    let bundle = bundle(cx)?;
    let service = SkillService {
        bundle: &bundle,
        dir: cx.dir,
    };
    let report = service.install(&project, &agents).map_err(failure)?;
    let text = t();
    let lines: Vec<String> = report
        .copies
        .iter()
        .map(|copy| {
            let template = if copy.result == CopyResult::AlreadyInstalled {
                text.cli_skill_already
            } else {
                text.cli_skill_installed
            };
            fill(
                template,
                &[
                    ("dir", copy.kind.dir()),
                    ("agents", &labels(&copy.agents)),
                    ("version", &report.version),
                ],
            )
        })
        .collect();
    Ok(with_kept(
        Report::new(project_json(&report), lines.join("\n")),
        &report,
    ))
}

/// Pulls every `--force <file>` pair out before the remaining options are parsed.
fn take_force(args: &[String]) -> Result<(BTreeSet<String>, Vec<String>), Failure> {
    let mut forced = BTreeSet::new();
    let mut rest = Vec::new();
    let mut items = args.iter();
    while let Some(arg) = items.next() {
        if arg == "--force" {
            let value = items.next().ok_or_else(|| {
                Failure::usage(fill(t().cli_missing_value, &[("flag", "--force")]))
            })?;
            forced.insert(normalize_file(value));
        } else {
            rest.push(arg.clone());
        }
    }
    Ok((forced, rest))
}

fn update(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let text = t();
    let (forced, rest) = take_force(args)?;
    let parsed = parse(&rest, &[], &["--all", "--force-all", "--downgrade"])?;
    let downgrade = parsed.switch("--downgrade");
    let force = match (parsed.switch("--force-all"), forced.is_empty()) {
        (true, false) => return Err(Failure::usage(text.cli_force_conflict)),
        (true, true) => Force::All,
        (false, true) => Force::Nothing,
        (false, false) => Force::Files(forced),
    };
    let bundle = bundle(cx)?;
    let service = SkillService {
        bundle: &bundle,
        dir: cx.dir,
    };
    if !parsed.switch("--all") {
        let project = match parsed.positional.as_slice() {
            [] => return Err(Failure::usage(text.cli_update_target)),
            _ => one_project(&parsed)?,
        };
        let report = if downgrade {
            service.downgrade(&project, &force)
        } else {
            service.update(&project, &force)
        }
        .map_err(failure)?;
        let message = fill(
            text.cli_skill_updated,
            &[("path", &shown(&report.path)), ("version", &report.version)],
        );
        let json = json!({ "projects": [project_json(&report)], "skipped": [], "newer": [] });
        return Ok(with_kept(Report::new(json, message), &report));
    }
    if let Some(extra) = parsed.positional.first() {
        return Err(extra_argument(extra));
    }
    if matches!(force, Force::Files(_)) {
        return Err(Failure::usage(text.cli_force_with_all));
    }
    if downgrade {
        return Err(Failure::usage(text.cli_downgrade_with_all));
    }
    let outcome = service.update_all(&force);
    let mut projects: Vec<Value> = outcome.updated.iter().map(project_json).collect();
    let mut lines = vec![fill(
        text.cli_skill_updated_all,
        &[("count", &outcome.updated.len().to_string())],
    )];
    for path in &outcome.skipped {
        lines.push(fill(text.cli_skill_skipped, &[("path", &shown(path))]));
    }
    for path in &outcome.newer {
        lines.push(fill(
            text.cli_skill_skipped_newer,
            &[("path", &shown(path))],
        ));
    }
    let mut result = Report::new(Value::Null, String::new());
    for (path, error) in &outcome.failed {
        let message = error.to_string();
        lines.push(fill(
            text.cli_skill_failed,
            &[("path", &shown(path)), ("error", &message)],
        ));
        projects.push(json!({
            "project": shown(path),
            "error": { "code": failure_code(error), "message": message },
        }));
        result = result.with_exit(Exit::Error);
    }
    for report in &outcome.updated {
        result = with_kept(result, report);
    }
    let skipped: Vec<String> = outcome.skipped.iter().map(|path| shown(path)).collect();
    let newer: Vec<String> = outcome.newer.iter().map(|path| shown(path)).collect();
    result.json = json!({ "projects": projects, "skipped": skipped, "newer": newer });
    result.text = lines.join("\n");
    Ok(result)
}

fn failure_code(error: &SkillError) -> &'static str {
    match error {
        SkillError::Missing(_) | SkillError::NotInstalled(_) => "not-found",
        SkillError::Unmanaged(_) => "unmanaged",
        SkillError::Marker(_) => "marker",
        SkillError::Newer(_) => "newer",
        SkillError::Bundle(_) => "bundle",
        SkillError::UnknownFile(_) => "usage",
        SkillError::Io(_) => "io",
    }
}

fn status_json(status: &ProjectStatus) -> Value {
    let copies: Vec<Value> = status
        .copies
        .iter()
        .map(|copy| {
            json!({
                "dir": copy.kind.dir(),
                "agents": agent_ids(&copy.agents),
                "version": copy.version,
                "commit": copy.commit,
                "updateAvailable": copy.update_available,
                "newerThanPackage": copy.newer_than_package,
                "localChanges": copy.changed,
                "deleted": copy.deleted,
            })
        })
        .collect();
    json!({
        "project": shown(&status.path),
        "pinned": status.pinned,
        "state": status.state().as_str(),
        "copies": copies,
    })
}

fn status_lines(status: &ProjectStatus, lines: &mut Vec<String>) {
    let text = t();
    lines.push(format!(
        "{} | {} | {} | {}",
        shown(&status.path),
        labels(&status.agents()),
        status.version_label(text),
        status.state().label(text),
    ));
    for copy in &status.copies {
        for path in &copy.changed {
            lines.push(fill(text.cli_skill_changed_line, &[("path", path)]));
        }
        for path in &copy.deleted {
            lines.push(fill(text.cli_skill_deleted_line, &[("path", path)]));
        }
    }
}

fn status(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let text = t();
    let parsed = parse(args, &[], &[])?;
    let bundle = bundle(cx)?;
    let service = SkillService {
        bundle: &bundle,
        dir: cx.dir,
    };
    let mut lines = vec![
        fill(
            text.cli_skill_bundle,
            &[("version", &bundle.version), ("commit", &bundle.commit)],
        ),
        text.cli_skill_status_header.to_owned(),
    ];
    let mut projects = Vec::new();
    let mut result = Report::new(Value::Null, String::new());
    match parsed.positional.as_slice() {
        [] => {
            let statuses = service.statuses();
            if statuses.is_empty() {
                lines.truncate(1);
                lines.push(text.cli_skill_no_projects.to_owned());
            }
            for (path, status) in statuses {
                match status {
                    Ok(status) => {
                        status_lines(&status, &mut lines);
                        projects.push(status_json(&status));
                    }
                    Err(error) => {
                        let message = error.to_string();
                        result = result.warn(fill(
                            text.cli_skill_failed,
                            &[("path", &shown(&path)), ("error", &message)],
                        ));
                        projects.push(json!({
                            "project": shown(&path),
                            "error": { "code": failure_code(&error), "message": message },
                        }));
                    }
                }
            }
        }
        [project] => {
            let status = service.status(&folder(project)?).map_err(failure)?;
            status_lines(&status, &mut lines);
            projects.push(status_json(&status));
        }
        [_, extra, ..] => return Err(extra_argument(extra)),
    }
    result.json = json!({
        "bundle": { "version": bundle.version, "commit": bundle.commit },
        "projects": projects,
    });
    result.text = lines.join("\n");
    Ok(result)
}

fn diff(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &[])?;
    let (project, file) = match parsed.positional.as_slice() {
        [project] => (folder(project)?, None),
        [project, file] => (folder(project)?, Some(normalize_file(file))),
        [] => return Err(Failure::usage(t().cli_missing_project)),
        [_, _, extra, ..] => return Err(extra_argument(extra)),
    };
    let bundle = bundle(cx)?;
    let service = SkillService {
        bundle: &bundle,
        dir: cx.dir,
    };
    let (path, diffs) = service.diff(&project, file.as_deref()).map_err(failure)?;
    let files: Vec<Value> = diffs
        .iter()
        .map(|item| json!({ "path": item.path, "diff": item.diff }))
        .collect();
    let human = if diffs.iter().all(|item| item.diff.is_empty()) {
        t().cli_skill_no_changes.to_owned()
    } else {
        diffs
            .iter()
            .map(|item| item.diff.trim_end())
            .collect::<Vec<_>>()
            .join("\n")
    };
    Ok(Report::new(
        json!({ "project": shown(&path), "files": files }),
        human,
    ))
}

fn pin(args: &[String], cx: &mut Context, pinned: bool) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &[])?;
    let project = one_project(&parsed)?;
    let bundle = bundle(cx)?;
    let service = SkillService {
        bundle: &bundle,
        dir: cx.dir,
    };
    let path = service.set_pinned(&project, pinned).map_err(failure)?;
    let template = if pinned {
        t().cli_skill_pinned
    } else {
        t().cli_skill_unpinned
    };
    Ok(Report::new(
        json!({ "project": shown(&path), "pinned": pinned }),
        fill(template, &[("path", &shown(&path))]),
    ))
}

fn list(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let text = t();
    let parsed = parse(args, &[], &[])?;
    if let Some(extra) = parsed.positional.first() {
        return Err(extra_argument(extra));
    }
    let bundle = bundle(cx)?;
    let service = SkillService {
        bundle: &bundle,
        dir: cx.dir,
    };
    let entries = service.projects();
    let projects: Vec<Value> = entries
        .iter()
        .map(|entry| json!({ "project": shown(&entry.path), "pinned": entry.pinned }))
        .collect();
    let human = if entries.is_empty() {
        text.cli_skill_no_projects.to_owned()
    } else {
        let rows: Vec<String> = entries
            .iter()
            .map(|entry| {
                let mark = if entry.pinned {
                    text.skill_state_pinned
                } else {
                    ""
                };
                format!("{} | {mark}", shown(&entry.path))
            })
            .collect();
        format!("{}\n{}", text.cli_skill_list_header, rows.join("\n"))
    };
    Ok(Report::new(json!({ "projects": projects }), human))
}

#[cfg(test)]
mod tests {
    use super::normalize_file;
    use crate::cli::testing::Harness;
    use crate::cli::Exit;
    use crate::skill::testing::{TestBundle, TestProject};

    const V1: [(&str, &str); 3] = [
        ("SKILL.md", "skill v1\n"),
        ("LICENSE", "license\n"),
        ("commands/gputw-debug.md", "debug v1\n"),
    ];

    fn harness(bundle: &TestBundle) -> Harness {
        let mut harness = Harness::create();
        harness.skill = Some(bundle.bundle.clone());
        harness
    }

    fn path(project: &TestProject) -> String {
        project.path.display().to_string()
    }

    #[test]
    fn install_status_diff_and_update_report_local_changes() {
        let bundle = TestBundle::create("1.3.0", &V1);
        let mut harness = harness(&bundle);
        let project = TestProject::create();
        let installed = harness.run(&["skill", "install", &path(&project), "--agent", "codex"]);
        assert_eq!(installed.exit, Exit::Success, "{}", installed.stderr);
        assert_eq!(installed.json["copies"][0]["dir"], ".agents/skills/gputw");
        assert_eq!(installed.json["copies"][0]["result"], "installed");
        assert_eq!(project.read(".claude/skills/gputw/SKILL.md"), None);

        project.write(".agents/skills/gputw/SKILL.md", "mine\n");
        let status = harness.run(&["skill", "status", &path(&project)]);
        assert_eq!(status.json["projects"][0]["state"], "local-changes");
        assert_eq!(
            status.json["projects"][0]["copies"][0]["localChanges"][0],
            ".agents/skills/gputw/SKILL.md"
        );
        let diff = harness.run(&["skill", "diff", &path(&project)]);
        assert!(diff.json["files"][0]["diff"]
            .as_str()
            .unwrap()
            .contains("-mine\n+skill v1\n"));

        let kept = harness.run(&["skill", "update", &path(&project)]);
        assert_eq!(kept.exit, Exit::Success);
        assert_eq!(
            kept.json["projects"][0]["copies"][0]["kept"][0],
            ".agents/skills/gputw/SKILL.md"
        );
        assert!(kept.stderr.contains(".agents/skills/gputw/SKILL.md"));
        let forced = harness.run(&[
            "skill",
            "update",
            &path(&project),
            "--force",
            r".agents\skills\gputw\SKILL.md",
        ]);
        assert_eq!(forced.exit, Exit::Success, "{}", forced.stderr);
        assert_eq!(
            project.read(".agents/skills/gputw/SKILL.md").as_deref(),
            Some("skill v1\n")
        );
    }

    #[test]
    fn pins_and_the_project_list() {
        let bundle = TestBundle::create("1.3.0", &V1);
        let mut harness = harness(&bundle);
        let project = TestProject::create();
        harness.run(&["skill", "install", &path(&project)]);
        let pinned = harness.run(&["skill", "pin", &path(&project)]);
        assert_eq!(pinned.json["pinned"], true);
        let listed = harness.run(&["skill", "list"]);
        assert_eq!(listed.json["projects"][0]["pinned"], true);
        let all = harness.run(&["skill", "update", "--all"]);
        assert_eq!(all.exit, Exit::Success);
        assert_eq!(
            all.json["skipped"][0],
            listed.json["projects"][0]["project"]
        );
        assert_eq!(
            harness.run(&["skill", "unpin", &path(&project)]).json["pinned"],
            false
        );
    }

    #[test]
    fn only_downgrade_takes_a_project_back_to_an_older_skill() {
        let old = TestBundle::create("1.3.0", &V1);
        let new = TestBundle::create("1.4.0", &V1);
        let mut harness = harness(&new);
        let project = TestProject::create();
        harness.run(&["skill", "install", &path(&project), "--agent", "codex"]);
        harness.skill = Some(old.bundle.clone());

        let status = harness.run(&["skill", "status", &path(&project)]);
        assert_eq!(status.json["projects"][0]["state"], "newer-than-package");
        let forced = harness.run(&["skill", "update", &path(&project), "--force-all"]);
        assert_eq!(forced.exit, Exit::Error);
        assert_eq!(forced.json["error"]["code"], "newer");
        assert!(forced.json["error"]["message"]
            .as_str()
            .unwrap()
            .contains("--downgrade"));
        let all = harness.run(&["skill", "update", "--all", "--force-all"]);
        assert_eq!(all.exit, Exit::Success, "{}", all.stderr);
        assert_eq!(all.json["projects"].as_array().unwrap().len(), 0);
        assert_eq!(all.json["newer"][0], status.json["projects"][0]["project"]);
        assert_eq!(all.json["skipped"].as_array().unwrap().len(), 0);
        assert_eq!(
            harness
                .run(&["skill", "update", "--all", "--downgrade"])
                .exit,
            Exit::Usage
        );

        let back = harness.run(&["skill", "update", &path(&project), "--downgrade"]);
        assert_eq!(back.exit, Exit::Success, "{}", back.stderr);
        assert_eq!(back.json["projects"][0]["version"], "1.3.0");
        let status = harness.run(&["skill", "status", &path(&project)]);
        assert_eq!(status.json["projects"][0]["state"], "latest");
    }

    #[test]
    fn errors_map_to_exit_codes() {
        let bundle = TestBundle::create("1.3.0", &V1);
        let mut harness = harness(&bundle);
        let project = TestProject::create();
        let missing = project.path.join("missing").display().to_string();
        assert_eq!(
            harness.run(&["skill", "install", &missing]).exit,
            Exit::NotFound
        );
        assert_eq!(
            harness.run(&["skill", "status", &path(&project)]).exit,
            Exit::NotFound
        );
        project.write(".claude/skills/gputw/SKILL.md", "clone");
        let unmanaged = harness.run(&["skill", "install", &path(&project), "--agent", "claude"]);
        assert_eq!(unmanaged.exit, Exit::Error);
        assert_eq!(unmanaged.json["error"]["code"], "unmanaged");
        assert_eq!(
            harness
                .run(&["skill", "install", &path(&project), "--agent", "cursor"])
                .exit,
            Exit::Usage
        );
        assert_eq!(harness.run(&["skill", "update"]).exit, Exit::Usage);
        assert_eq!(
            harness
                .run(&["skill", "update", "--all", "--force", "x", "--force-all"])
                .exit,
            Exit::Usage
        );
        assert_eq!(
            harness
                .run(&["skill", "update", "--all", "--force", "x"])
                .exit,
            Exit::Usage
        );
        harness.skill = None;
        let no_bundle = harness.run(&["skill", "list"]);
        assert_eq!(no_bundle.exit, Exit::Error);
        assert_eq!(no_bundle.json["error"]["code"], "bundle");
    }

    #[test]
    fn force_paths_accept_windows_separators() {
        assert_eq!(
            normalize_file(r".\.claude\commands\gputw-debug.md"),
            ".claude/commands/gputw-debug.md"
        );
        assert_eq!(
            normalize_file(".agents/skills/gputw/SKILL.md"),
            ".agents/skills/gputw/SKILL.md"
        );
    }
}
