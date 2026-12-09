//! `key …` and `connections`.

use super::{parse, Context, Exit, Failure, Parsed, Report};
use crate::clock::{filetime_to_unix, format_local, Date};
use crate::connections;
use crate::keys::manager::{KeyError, NewKey, DAILY_PROBE_AGE};
use crate::keys::name::KeyName;
use crate::keys::probe::Probe;
use crate::keys::resolve::{self, KeySource, ResolveError};
use crate::keys::secret::Secret;
use crate::keys::status::KeyState;
use crate::mcp_config;
use crate::text::{fill, t};
use serde_json::{json, Value};
use std::io;

const IMPORTED_NAME: &str = "imported";

pub fn run(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let Some((command, rest)) = args.split_first() else {
        return Err(Failure::usage(t().cli_usage));
    };
    match command.as_str() {
        "list" => list(rest, cx),
        "add" => store(rest, cx, false),
        "rotate" => store(rest, cx, true),
        "rename" => rename(rest, cx),
        "remove" => remove(rest, cx),
        "default" => default_key(rest, cx),
        "check" => check(rest, cx),
        "expires" => expires(rest, cx),
        "command" => command_line(rest, cx),
        "resolve" => resolve_key(rest, cx),
        "import-env" => import_env(rest, cx),
        _ => Err(Failure::usage(t().cli_usage)),
    }
}

pub(super) fn key_name(text: &str) -> Result<KeyName, Failure> {
    KeyName::parse(text).ok_or_else(|| Failure::usage(t().invalid_key_name))
}

pub(super) fn extra_argument(argument: &str) -> Failure {
    Failure::usage(fill(t().cli_extra_arguments, &[("argument", argument)]))
}

pub(super) fn one_name(parsed: &Parsed) -> Result<KeyName, Failure> {
    match parsed.positional.as_slice() {
        [name] => key_name(name),
        [] => Err(Failure::usage(t().cli_missing_name)),
        [_, extra, ..] => Err(extra_argument(extra)),
    }
}

pub(super) fn no_positional(parsed: &Parsed) -> Result<(), Failure> {
    match parsed.positional.first() {
        Some(extra) => Err(extra_argument(extra)),
        None => Ok(()),
    }
}

pub(super) fn parse_expiry(text: &str) -> Result<Option<Date>, Failure> {
    if text == "never" {
        return Ok(None);
    }
    Date::parse(text)
        .map(Some)
        .ok_or_else(|| Failure::usage(t().cli_bad_date))
}

fn list(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &["--check"])?;
    no_positional(&parsed)?;
    let manager = cx.manager();
    if parsed.switch("--check") {
        manager
            .check_all(Some(DAILY_PROBE_AGE))
            .map_err(Failure::io)?;
    }
    let entries = manager.list().map_err(Failure::io)?;
    let active = (cx.connections)();
    let text = t();
    let keys: Vec<Value> = entries
        .iter()
        .map(|entry| {
            json!({
                "name": entry.name.as_str(),
                "default": entry.is_default,
                "tail": entry.tail,
                "expires": entry.expires.map(|date| date.to_string()),
                "status": entry.state.as_str(),
                "daysLeft": entry.state.days_left(),
                "checkedAt": entry.checked_at,
                "connections": connections::count_for(&active, &entry.name),
            })
        })
        .collect();
    let lines: Vec<String> = entries
        .iter()
        .map(|entry| {
            format!(
                "{} | {} | {} | {} | …{} | {}",
                entry.name,
                if entry.is_default {
                    text.cli_default_mark
                } else {
                    ""
                },
                entry
                    .expires
                    .map_or_else(|| text.never_expires.to_owned(), |date| date.to_string()),
                entry.state.label(text),
                entry.tail,
                connections::count_for(&active, &entry.name),
            )
        })
        .collect();
    let human = if lines.is_empty() {
        text.cli_no_keys.to_owned()
    } else {
        format!("{}\n{}", text.cli_list_header, lines.join("\n"))
    };
    Ok(Report::new(json!({ "keys": keys }), human))
}

fn store(args: &[String], cx: &mut Context, replace: bool) -> Result<Report, Failure> {
    let parsed = parse(
        args,
        &["--expires"],
        &["--default", "--stdin", "--no-check"],
    )?;
    let name = one_name(&parsed)?;
    let expires = match parsed.value("--expires") {
        Some(text) => parse_expiry(text)?,
        None => None,
    };
    let exists = cx.manager().exists(&name).map_err(Failure::io)?;
    if exists && !replace {
        return Err(Failure::key(KeyError::Exists(name)));
    }
    if !exists && replace {
        return Err(Failure::not_found(&name));
    }
    let secret = match cx.prompt.secret(&name, parsed.switch("--stdin")) {
        Ok(Some(secret)) => secret,
        Ok(None) => return Err(Failure::cancelled()),
        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
            return Err(Failure::error("invalid-input", t().key_input_invalid))
        }
        Err(error) => return Err(Failure::io(error)),
    };
    let manager = cx.manager();
    let probe = (!parsed.switch("--no-check")).then(|| manager.probe(&secret));
    if probe == Some(Probe::Rejected) {
        return Err(Failure::rejected());
    }
    let tail = secret.tail();
    let key = NewKey {
        name: name.clone(),
        secret,
        expires,
        make_default: parsed.switch("--default"),
    };
    manager
        .save_key(key, probe, replace)
        .map_err(Failure::key)?;
    let entries = manager.list().map_err(Failure::io)?;
    let has_default = entries.iter().any(|entry| entry.is_default);
    let entry = entries.iter().find(|entry| entry.name == name);
    let is_default = entry.is_some_and(|entry| entry.is_default);
    let state = entry.map_or(KeyState::Unchecked, |entry| entry.state);
    let text = t();
    let template = if replace {
        text.cli_key_rotated
    } else {
        text.cli_key_added
    };
    let mut report = Report::new(
        json!({
            "name": name.as_str(),
            "default": is_default,
            "status": state.as_str(),
            "tail": tail,
        }),
        fill(template, &[("name", name.as_str()), ("tail", &tail)]),
    );
    if probe == Some(Probe::Unreachable) {
        report = report.warn(fill(text.cli_saved_unchecked, &[("name", name.as_str())]));
    }
    if !has_default {
        report = report.warn(fill(text.cli_hint_default, &[("name", name.as_str())]));
    }
    Ok(report)
}

fn rename(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &[])?;
    let (old, new) = match parsed.positional.as_slice() {
        [old, new] => (key_name(old)?, key_name(new)?),
        [_, _, extra, ..] => return Err(extra_argument(extra)),
        _ => return Err(Failure::usage(t().cli_missing_name)),
    };
    let was_default = cx.manager().rename(&old, &new).map_err(Failure::key)?;
    let active = (cx.connections)()
        .into_iter()
        .filter(|connection| {
            connection.source == KeySource::Flag && connection.key.as_ref() == Some(&old)
        })
        .count();
    let text = t();
    let values = [("old", old.as_str()), ("new", new.as_str())];
    let mut report = Report::new(
        json!({ "name": new.as_str(), "previous": old.as_str(), "default": was_default }),
        fill(text.cli_renamed, &values),
    )
    .warn(fill(text.cli_rename_update_clients, &values));
    if active > 0 {
        report = report.warn(fill(
            text.cli_rename_active,
            &[("count", &active.to_string()), ("old", old.as_str())],
        ));
    }
    Ok(report)
}

fn remove(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &["--yes"])?;
    let name = one_name(&parsed)?;
    if !cx.manager().exists(&name).map_err(Failure::io)? {
        return Err(Failure::not_found(&name));
    }
    if !parsed.switch("--yes") {
        let question = fill(t().cli_confirm_remove, &[("name", name.as_str())]);
        match cx.prompt.confirm(&question) {
            None => return Err(Failure::usage(t().cli_remove_needs_yes)),
            Some(false) => return Err(Failure::cancelled()),
            Some(true) => {}
        }
    }
    let was_default = cx.manager().remove(&name).map_err(Failure::key)?;
    let text = t();
    let mut report = Report::new(
        json!({ "removed": name.as_str(), "wasDefault": was_default }),
        fill(text.cli_removed, &[("name", name.as_str())]),
    );
    if was_default {
        report = report.warn(text.cli_removed_default);
    }
    Ok(report)
}

fn default_key(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &["--clear"])?;
    let manager = cx.manager();
    let text = t();
    match (parsed.positional.as_slice(), parsed.switch("--clear")) {
        ([], false) => {
            let current = manager.default_key().map_err(Failure::io)?;
            let human = current.as_ref().map_or_else(
                || text.cli_no_default.to_owned(),
                |name| fill(text.cli_default_is, &[("name", name.as_str())]),
            );
            Ok(Report::new(
                json!({ "default": current.as_ref().map(KeyName::as_str) }),
                human,
            ))
        }
        ([], true) => {
            manager.set_default(None).map_err(Failure::key)?;
            Ok(Report::new(
                json!({ "default": null }),
                text.cli_default_cleared,
            ))
        }
        ([name], false) => {
            let name = key_name(name)?;
            manager.set_default(Some(&name)).map_err(Failure::key)?;
            Ok(Report::new(
                json!({ "default": name.as_str() }),
                fill(text.cli_default_set, &[("name", name.as_str())]),
            ))
        }
        ([_, extra, ..], _) => Err(extra_argument(extra)),
        ([_], true) => Err(Failure::usage(text.cli_usage)),
    }
}

fn check(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &["--all"])?;
    let manager = cx.manager();
    let text = t();
    let names: Vec<KeyName> = match (parsed.positional.as_slice(), parsed.switch("--all")) {
        ([name], false) => vec![key_name(name)?],
        ([], true) => manager
            .load()
            .map_err(Failure::io)?
            .keys
            .into_keys()
            .collect(),
        ([], false) => vec![manager
            .default_key()
            .map_err(Failure::io)?
            .ok_or_else(|| Failure::usage(text.cli_needs_default))?],
        ([_, extra, ..], _) => return Err(extra_argument(extra)),
        ([_], true) => return Err(Failure::usage(text.cli_usage)),
    };
    let mut exit = Exit::Success;
    let mut results = Vec::new();
    let mut lines = Vec::new();
    for name in names {
        let (state, probe) = manager.check(&name, None).map_err(Failure::key)?;
        let probe = probe.unwrap_or(Probe::Unreachable);
        match probe {
            Probe::Rejected => exit = Exit::Rejected,
            Probe::Unreachable if exit == Exit::Success => exit = Exit::Unreachable,
            _ => {}
        }
        let status = if probe == Probe::Unreachable {
            text.probe_unreachable.to_owned()
        } else {
            state.label(text)
        };
        lines.push(fill(
            text.cli_check_result,
            &[("name", name.as_str()), ("status", &status)],
        ));
        results.push(json!({
            "name": name.as_str(),
            "status": state.as_str(),
            "probe": probe.as_str(),
        }));
    }
    Ok(Report::new(json!({ "results": results }), lines.join("\n")).with_exit(exit))
}

fn expires(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &[])?;
    let (name, date) = match parsed.positional.as_slice() {
        [name, date] => (key_name(name)?, parse_expiry(date)?),
        [_, _, extra, ..] => return Err(extra_argument(extra)),
        _ => return Err(Failure::usage(t().cli_usage)),
    };
    cx.manager().set_expiry(&name, date).map_err(Failure::key)?;
    let text = t();
    let shown = date.map_or_else(|| text.never_expires.to_owned(), |date| date.to_string());
    Ok(Report::new(
        json!({ "name": name.as_str(), "expires": date.map(|date| date.to_string()) }),
        fill(
            text.cli_expiry_set,
            &[("name", name.as_str()), ("date", &shown)],
        ),
    ))
}

fn command_line(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &["--client"], &[])?;
    let key = match parsed.positional.as_slice() {
        [] => None,
        [name] => Some(key_name(name)?),
        [_, extra, ..] => return Err(extra_argument(extra)),
    };
    if let Some(name) = &key {
        if !cx.manager().exists(name).map_err(Failure::io)? {
            return Err(Failure::not_found(name));
        }
    }
    let mut report = match parsed.value("--client").unwrap_or("codex") {
        "codex" => {
            let command = mcp_config::codex_command(&cx.launcher, key.as_ref());
            Report::new(json!({ "client": "codex", "command": command }), command)
        }
        "json" => {
            let config = mcp_config::json_config(&cx.launcher, key.as_ref());
            let pretty = serde_json::to_string_pretty(&config).unwrap_or_default();
            Report::new(json!({ "client": "json", "config": config }), pretty)
        }
        other => {
            return Err(Failure::usage(fill(
                t().cli_unknown_client,
                &[("client", other)],
            )))
        }
    };
    if cx.in_temp {
        report = report.warn(t().cli_launcher_in_temp);
    }
    Ok(report)
}

fn resolve_key(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &["--key"], &[])?;
    no_positional(&parsed)?;
    let flag = parsed.value("--key").map(key_name).transpose()?;
    let default = cx.manager().default_key().map_err(Failure::io)?;
    let resolution = resolve::resolve(
        flag.as_ref(),
        (cx.client_env)(),
        default.as_ref(),
        cx.vault,
        cx.legacy,
    )
    .map_err(|error| match error {
        ResolveError::Missing(name) => Failure::not_found(&name),
        ResolveError::Unreadable(_, error) => Failure::io(error),
    })?;
    let text = t();
    let source = resolution.source.label(text);
    let human = match &resolution.name {
        Some(name) => fill(
            text.cli_resolve_named,
            &[("name", name.as_str()), ("source", source)],
        ),
        None => fill(text.cli_resolve_unnamed, &[("source", source)]),
    };
    Ok(Report::new(
        json!({
            "source": resolution.source.as_str(),
            "name": resolution.name.as_ref().map(KeyName::as_str),
            "tail": resolution.secret.as_ref().map(Secret::tail),
        }),
        human,
    ))
}

fn import_env(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &["--name"], &["--remove-env", "--no-check"])?;
    no_positional(&parsed)?;
    let name = key_name(parsed.value("--name").unwrap_or(IMPORTED_NAME))?;
    let legacy = cx.legacy.read().ok_or_else(|| Failure {
        exit: Exit::NotFound,
        code: "not-found",
        message: t().cli_no_legacy_key.to_owned(),
    })?;
    // Clean and validate the hand-typed variable like every other entry path.
    let secret = Secret::from_input(legacy.expose())
        .ok_or_else(|| Failure::error("invalid-input", t().key_input_invalid))?;
    drop(legacy);
    let manager = cx.manager();
    let probe = (!parsed.switch("--no-check")).then(|| manager.probe(&secret));
    if probe == Some(Probe::Rejected) {
        return Err(Failure::rejected());
    }
    let made_default = manager
        .import(secret, name.clone(), probe)
        .map_err(Failure::key)?;
    let removed = parsed.switch("--remove-env");
    if removed {
        cx.legacy.remove().map_err(Failure::io)?;
    }
    let text = t();
    let mut report = Report::new(
        json!({ "name": name.as_str(), "default": made_default, "removedEnv": removed }),
        fill(text.cli_imported, &[("name", name.as_str())]),
    );
    if made_default {
        report = report.warn(text.cli_imported_default);
    }
    if removed {
        report = report.warn(text.cli_env_removed);
    }
    if probe == Some(Probe::Unreachable) {
        report = report.warn(fill(text.cli_saved_unchecked, &[("name", name.as_str())]));
    }
    Ok(report)
}

pub fn connections(args: &[String], cx: &mut Context) -> Result<Report, Failure> {
    let parsed = parse(args, &[], &[])?;
    no_positional(&parsed)?;
    let active = (cx.connections)();
    let text = t();
    let offset = cx.clock.utc_offset();
    let rows: Vec<Value> = active
        .iter()
        .map(|connection| {
            json!({
                "pid": connection.pid,
                "client": connection.client,
                "key": connection.key.as_ref().map(KeyName::as_str),
                "source": connection.source.as_str(),
                "startedAt": filetime_to_unix(connection.created),
            })
        })
        .collect();
    let lines: Vec<String> = active
        .iter()
        .map(|connection| {
            let client = if connection.client.is_empty() {
                text.unknown_client_name
            } else {
                connection.client.as_str()
            };
            format!(
                "{} | {} | {} | {} | {}",
                connection.pid,
                client,
                connection.key.as_ref().map_or("", KeyName::as_str),
                connection.source.label(text),
                format_local(filetime_to_unix(connection.created), offset),
            )
        })
        .collect();
    let human = if lines.is_empty() {
        text.cli_no_connections.to_owned()
    } else {
        format!("{}\n{}", text.cli_connections_header, lines.join("\n"))
    };
    Ok(Report::new(json!({ "connections": rows }), human))
}

#[cfg(test)]
mod tests {
    use crate::cli::testing::Harness;
    use crate::cli::Exit;
    use crate::connections::Connection;
    use crate::keys::name::KeyName;
    use crate::keys::probe::Probe;
    use crate::keys::resolve::KeySource;
    use crate::mcp_config::codex_command;
    use crate::text::{fill, t};
    use std::path::Path;

    #[test]
    fn rename_moves_the_default_and_reminds_about_clients() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &["--default"]);
        harness.connections = vec![Connection {
            pid: 7,
            created: 1,
            client: "codex.exe".into(),
            key: KeyName::parse("school"),
            source: KeySource::Flag,
        }];
        let renamed = harness.run(&["key", "rename", "school", "campus"]);
        assert_eq!(renamed.exit, Exit::Success);
        assert_eq!(renamed.json["name"], "campus");
        assert_eq!(renamed.json["previous"], "school");
        assert_eq!(renamed.json["default"], true);
        let values = [("old", "school"), ("new", "campus")];
        assert!(renamed
            .stderr
            .contains(&fill(t().cli_rename_update_clients, &values)));
        assert!(renamed.stderr.contains(&fill(
            t().cli_rename_active,
            &[("count", "1"), ("old", "school")]
        )));
        assert_eq!(
            harness.run(&["key", "rename", "school", "x"]).exit,
            Exit::NotFound
        );
    }

    #[test]
    fn remove_needs_confirmation() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &["--default"]);
        assert_eq!(harness.run(&["key", "remove", "school"]).exit, Exit::Usage);
        harness.prompt.confirm = Some(false);
        assert_eq!(
            harness.run(&["key", "remove", "school"]).exit,
            Exit::Cancelled
        );
        let removed = harness.run(&["key", "remove", "school", "--yes"]);
        assert_eq!(removed.exit, Exit::Success);
        assert_eq!(removed.json["wasDefault"], true);
        assert!(removed.stderr.contains(t().cli_removed_default));
        assert_eq!(
            harness.run(&["key", "remove", "school", "--yes"]).exit,
            Exit::NotFound
        );
    }

    #[test]
    fn default_shows_sets_and_clears() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &[]);
        assert_eq!(
            harness.run(&["key", "default"]).json["default"],
            serde_json::Value::Null
        );
        assert_eq!(
            harness.run(&["key", "default", "school"]).json["default"],
            "school"
        );
        assert_eq!(harness.run(&["key", "default"]).json["default"], "school");
        assert_eq!(
            harness.run(&["key", "default", "--clear"]).exit,
            Exit::Success
        );
        assert_eq!(
            harness.run(&["key", "default"]).json["default"],
            serde_json::Value::Null
        );
        assert_eq!(
            harness.run(&["key", "default", "missing"]).exit,
            Exit::NotFound
        );
    }

    #[test]
    fn check_reports_rejected_and_unreachable_keys() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &["--no-check"]);
        harness.add("lab", "gputw_live_bbbb2222", &["--no-check"]);
        assert_eq!(harness.run(&["key", "check"]).exit, Exit::Usage);
        harness.prober.result.set(Probe::Rejected);
        let rejected = harness.run(&["key", "check", "school"]);
        assert_eq!(rejected.exit, Exit::Rejected);
        assert_eq!(rejected.json["results"][0]["status"], "rejected");
        harness.prober.result.set(Probe::Unreachable);
        let unreachable = harness.run(&["key", "check", "--all"]);
        assert_eq!(unreachable.exit, Exit::Unreachable);
        assert_eq!(unreachable.json["results"].as_array().unwrap().len(), 2);
        assert_eq!(unreachable.json["results"][0]["probe"], "unreachable");
    }

    #[test]
    fn expiry_dates_can_be_set_and_cleared() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &[]);
        let set = harness.run(&["key", "expires", "school", "2027-01-31"]);
        assert_eq!(set.json["expires"], "2027-01-31");
        let cleared = harness.run(&["key", "expires", "school", "never"]);
        assert_eq!(cleared.json["expires"], serde_json::Value::Null);
        assert_eq!(
            harness.run(&["key", "expires", "school", "soon"]).exit,
            Exit::Usage
        );
    }

    #[test]
    fn registration_commands_never_contain_the_key() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &[]);
        let codex = harness.run(&["key", "command", "school"]);
        let launcher = Path::new(r"C:\Tools\GPUtw-MCP\gputw-mcp.exe");
        let name = KeyName::parse("school").unwrap();
        assert_eq!(codex.json["command"], codex_command(launcher, Some(&name)));
        assert!(!codex.json.to_string().contains("aaaa1111"));
        let json = harness.run(&["key", "command", "--client", "json"]);
        assert_eq!(
            json.json["config"]["mcpServers"]["gputw"]["args"],
            serde_json::json!(["--stdio"])
        );
        assert_eq!(
            harness.run(&["key", "command", "--client", "vim"]).exit,
            Exit::Usage
        );
        assert_eq!(
            harness.run(&["key", "command", "missing"]).exit,
            Exit::NotFound
        );
        harness.in_temp = true;
        assert!(harness
            .run(&["key", "command"])
            .stderr
            .contains(t().cli_launcher_in_temp));
    }

    #[test]
    fn resolve_explains_which_key_stdio_would_use() {
        let mut harness = Harness::create();
        assert_eq!(harness.run(&["key", "resolve"]).json["source"], "none");
        harness.add("school", "gputw_live_aaaa1111", &["--default"]);
        let default = harness.run(&["key", "resolve"]);
        assert_eq!(
            (
                default.json["source"].as_str(),
                default.json["name"].as_str()
            ),
            (Some("default"), Some("school"))
        );
        assert_eq!(default.json["tail"], "1111");
        *harness.legacy.value.borrow_mut() = Some("gputw_live_regg4444".into());
        harness.client_env = Some("gputw_live_regg4444".into());
        assert_eq!(harness.run(&["key", "resolve"]).json["source"], "default");
        harness.client_env = Some("gputw_live_envv3333".into());
        assert_eq!(
            harness.run(&["key", "resolve"]).json["source"],
            "client-env"
        );
        assert_eq!(
            harness.run(&["key", "resolve", "--key", "school"]).json["source"],
            "flag"
        );
        assert_eq!(
            harness.run(&["key", "resolve", "--key", "missing"]).exit,
            Exit::NotFound
        );
    }

    #[test]
    fn import_env_creates_a_named_key_and_can_remove_the_variable() {
        let mut harness = Harness::create();
        assert_eq!(harness.run(&["key", "import-env"]).exit, Exit::NotFound);
        *harness.legacy.value.borrow_mut() = Some("gputw_live_bad\u{1}X-Injected".into());
        let invalid = harness.run(&["key", "import-env"]);
        assert_eq!(invalid.json["error"]["code"], "invalid-input");
        assert!(harness.run(&["key", "list"]).json["keys"]
            .as_array()
            .unwrap()
            .is_empty());
        *harness.legacy.value.borrow_mut() = Some("  \"gputw_live_regg4444\"  ".into());
        let imported = harness.run(&["key", "import-env", "--remove-env"]);
        assert_eq!(imported.exit, Exit::Success);
        assert_eq!(imported.json["name"], "imported");
        assert_eq!(imported.json["default"], true);
        assert_eq!(imported.json["removedEnv"], true);
        assert!(harness.legacy.value.borrow().is_none());
        assert_eq!(
            harness.run(&["key", "list"]).json["keys"][0]["tail"],
            "4444"
        );
    }

    #[test]
    fn added_keys_are_listed_by_their_tail_only() {
        let mut harness = Harness::create();
        let added = harness.add("school", "gputw_live_aaaabbbb1111", &["--default"]);
        assert_eq!(added.exit, Exit::Success);
        assert_eq!(added.json["name"], "school");
        assert_eq!(added.json["default"], true);
        assert_eq!(added.json["status"], "valid");
        assert_eq!(added.json["tail"], "1111");
        let listed = harness.run(&["key", "list"]);
        assert_eq!(listed.exit, Exit::Success);
        let key = &listed.json["keys"][0];
        assert_eq!(
            (key["name"].as_str(), key["tail"].as_str()),
            (Some("school"), Some("1111"))
        );
        assert_eq!(key["expires"], serde_json::Value::Null);
        assert!(!listed.json.to_string().contains("aaaabbbb"));
    }

    #[test]
    fn rejected_keys_are_saved_only_with_no_check() {
        let mut harness = Harness::create();
        harness.prober.result.set(Probe::Rejected);
        let refused = harness.add("school", "gputw_live_aaaa1111", &[]);
        assert_eq!(refused.exit, Exit::Rejected);
        assert_eq!(refused.json["error"]["code"], "rejected");
        assert_eq!(
            harness.run(&["key", "list"]).json["keys"],
            serde_json::json!([])
        );
        let saved = harness.add("school", "gputw_live_aaaa1111", &["--no-check"]);
        assert_eq!(saved.exit, Exit::Success);
        assert_eq!(saved.json["status"], "unchecked");
        assert_eq!(harness.prober.calls.get(), 1);
    }

    #[test]
    fn unreachable_gputw_saves_the_key_unchecked_with_a_warning() {
        let mut harness = Harness::create();
        harness.prober.result.set(Probe::Unreachable);
        let saved = harness.add("school", "gputw_live_aaaa1111", &["--default"]);
        assert_eq!(saved.exit, Exit::Success);
        assert_eq!(saved.json["status"], "unchecked");
        assert!(saved
            .stderr
            .contains(&fill(t().cli_saved_unchecked, &[("name", "school")])));
    }

    #[test]
    fn add_refuses_duplicates_and_rotate_requires_a_key() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &[]);
        let duplicate = harness.add("school", "gputw_live_bbbb2222", &[]);
        assert_eq!(duplicate.exit, Exit::Error);
        assert_eq!(duplicate.json["error"]["code"], "exists");
        harness.prompt.secrets.push("gputw_live_cccc3333".into());
        let missing = harness.run(&["key", "rotate", "other"]);
        assert_eq!(missing.exit, Exit::NotFound);
    }

    #[test]
    fn rotation_replaces_the_key_and_sets_the_new_expiry() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &[]);
        harness.prompt.secrets.push("gputw_live_dddd4444".into());
        let rotated = harness.run(&["key", "rotate", "school", "--expires", "2027-01-31"]);
        assert_eq!(rotated.exit, Exit::Success);
        assert_eq!(rotated.json["tail"], "4444");
        let key = &harness.run(&["key", "list"]).json["keys"][0];
        assert_eq!(key["expires"], "2027-01-31");
    }

    #[test]
    fn cancelled_and_invalid_input_exit_without_saving() {
        let mut harness = Harness::create();
        assert_eq!(harness.run(&["key", "add", "school"]).exit, Exit::Cancelled);
        let invalid = harness.add("school", "gputw_live_金鑰", &[]);
        assert_eq!(invalid.exit, Exit::Error);
        assert_eq!(invalid.json["error"]["code"], "invalid-input");
        assert_eq!(
            harness.run(&["key", "list"]).json["keys"],
            serde_json::json!([])
        );
    }

    #[test]
    fn bad_names_and_dates_fail_before_asking_for_the_key() {
        let mut harness = Harness::create();
        assert_eq!(harness.run(&["key", "add", "Bad Name"]).exit, Exit::Usage);
        assert_eq!(
            harness
                .run(&["key", "add", "school", "--expires", "2026-02-30"])
                .exit,
            Exit::Usage
        );
        assert_eq!(
            harness.run(&["key", "add", "school", "extra"]).exit,
            Exit::Usage
        );
        assert_eq!(harness.prompt.asked, 0);
    }

    #[test]
    fn hint_appears_when_no_default_key_exists() {
        let mut harness = Harness::create();
        let added = harness.add("school", "gputw_live_aaaa1111", &[]);
        assert!(added
            .stderr
            .contains(&fill(t().cli_hint_default, &[("name", "school")])));
    }

    #[test]
    fn connections_are_listed_and_counted_per_key() {
        let mut harness = Harness::create();
        harness.add("school", "gputw_live_aaaa1111", &["--default"]);
        harness.connections = vec![Connection {
            pid: 42,
            created: 116_444_736_000_000_000 + 10_000_000,
            client: "codex.exe".into(),
            key: KeyName::parse("school"),
            source: KeySource::Flag,
        }];
        let listed = harness.run(&["connections"]);
        assert_eq!(listed.exit, Exit::Success);
        let connection = &listed.json["connections"][0];
        assert_eq!(connection["pid"], 42);
        assert_eq!(connection["key"], "school");
        assert_eq!(connection["source"], "flag");
        assert_eq!(connection["startedAt"], 1);
        assert_eq!(
            harness.run(&["key", "list"]).json["keys"][0]["connections"],
            1
        );
    }
}
