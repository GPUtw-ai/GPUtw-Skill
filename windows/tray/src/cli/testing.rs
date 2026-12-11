//! An in-memory CLI context for tests.

use super::{run, Context, Exit, Prompt};
use crate::clock::{Date, FixedClock};
use crate::connections::Connection;
use crate::data::TestDir;
use crate::keys::legacy::FakeLegacy;
use crate::keys::name::KeyName;
use crate::keys::probe::{FixedProber, Probe};
use crate::keys::secret::Secret;
use crate::keys::vault::MemoryVault;
use crate::skill::bundle::Bundle;
use serde_json::Value;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

#[derive(Default)]
pub struct ScriptedPrompt {
    /// Popped from the end for each key prompt; an empty list means the person cancelled.
    pub secrets: Vec<String>,
    pub confirm: Option<bool>,
    pub asked: usize,
}

impl Prompt for ScriptedPrompt {
    fn secret(&mut self, _name: &KeyName, _from_stdin: bool) -> io::Result<Option<Secret>> {
        self.asked += 1;
        match self.secrets.pop() {
            None => Ok(None),
            Some(raw) => Secret::from_input(&raw)
                .map(Some)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid key")),
        }
    }

    fn confirm(&mut self, _question: &str) -> Option<bool> {
        self.confirm
    }
}

pub struct Outcome {
    pub exit: Exit,
    pub json: Value,
    pub stderr: String,
}

pub struct Harness {
    pub vault: MemoryVault,
    pub prober: FixedProber,
    pub clock: FixedClock,
    pub dir: TestDir,
    pub legacy: FakeLegacy,
    pub prompt: ScriptedPrompt,
    pub connections: Vec<Connection>,
    pub client_env: Option<String>,
    pub in_temp: bool,
    pub skill: Option<Bundle>,
}

impl Harness {
    pub fn create() -> Self {
        Self {
            vault: MemoryVault::default(),
            prober: FixedProber::returning(Probe::Valid),
            clock: FixedClock::at(Date::new(2026, 12, 8).unwrap()),
            dir: TestDir::create(),
            legacy: FakeLegacy::default(),
            prompt: ScriptedPrompt::default(),
            connections: Vec::new(),
            client_env: None,
            in_temp: false,
            skill: None,
        }
    }

    /// Runs `gputw-mcp-cli --json <args>`.
    pub fn run(&mut self, args: &[&str]) -> Outcome {
        let connections = self.connections.clone();
        let list = move || connections.clone();
        let environment = self.client_env.clone();
        let client_env = move || environment.clone().and_then(Secret::new);
        let bundle = self.skill.clone();
        let skill_bundle = move || {
            bundle
                .clone()
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no test bundle"))
        };
        let mut cx = Context {
            vault: &self.vault,
            prober: &self.prober,
            clock: &self.clock,
            dir: &self.dir.dir,
            legacy: &self.legacy,
            prompt: &mut self.prompt,
            connections: &list,
            client_env: &client_env,
            launcher: PathBuf::from(r"C:\Tools\GPUtw-MCP\gputw-mcp.exe"),
            in_temp: self.in_temp,
            skill_bundle: &skill_bundle,
        };
        let mut arguments = vec![OsString::from("--json")];
        arguments.extend(args.iter().map(OsString::from));
        let mut out = Vec::new();
        let mut err = Vec::new();
        let exit = run(arguments, &mut cx, &mut out, &mut err);
        Outcome {
            exit,
            json: serde_json::from_slice(&out).unwrap_or(Value::Null),
            stderr: String::from_utf8_lossy(&err).into_owned(),
        }
    }

    /// `key add <name> <extra…>` answering the prompt with `secret`.
    pub fn add(&mut self, name: &str, secret: &str, extra: &[&str]) -> Outcome {
        self.prompt.secrets.push(secret.to_owned());
        let mut args = vec!["key", "add", name];
        args.extend_from_slice(extra);
        self.run(&args)
    }
}
