//! Which key a `--stdio` connection uses.

use crate::keys::legacy::LegacyEnv;
use crate::keys::name::KeyName;
use crate::keys::secret::Secret;
use crate::keys::vault::Vault;
use crate::text::{fill, t, Text};
use std::env;
use std::fmt;
use std::io;

pub const VARIABLE: &str = "GPUTW_API_KEY";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeySource {
    Flag,
    ClientEnv,
    Default,
    Registry,
    Unset,
}

impl KeySource {
    const ALL: [KeySource; 5] = [
        KeySource::Flag,
        KeySource::ClientEnv,
        KeySource::Default,
        KeySource::Registry,
        KeySource::Unset,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            KeySource::Flag => "flag",
            KeySource::ClientEnv => "client-env",
            KeySource::Default => "default",
            KeySource::Registry => "registry",
            KeySource::Unset => "none",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|source| source.as_str() == text)
    }

    pub fn label(self, text: &Text) -> &'static str {
        match self {
            KeySource::Flag => text.source_flag,
            KeySource::ClientEnv => text.source_client_env,
            KeySource::Default => text.source_default,
            KeySource::Registry => text.source_registry,
            KeySource::Unset => text.source_none,
        }
    }
}

pub struct Resolution {
    pub source: KeySource,
    pub name: Option<KeyName>,
    pub secret: Option<Secret>,
}

#[derive(Debug)]
pub enum ResolveError {
    Missing(KeyName),
    Unreadable(KeyName, io::Error),
}

impl fmt::Display for ResolveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = t();
        let message = match self {
            ResolveError::Missing(name) => {
                fill(text.key_missing_refuse, &[("name", name.as_str())])
            }
            ResolveError::Unreadable(name, error) => fill(
                text.key_unreadable_refuse,
                &[("name", name.as_str()), ("error", &error.to_string())],
            ),
        };
        formatter.write_str(&message)
    }
}

impl std::error::Error for ResolveError {}

pub fn resolve(
    flag: Option<&KeyName>,
    client_env: Option<Secret>,
    default: Option<&KeyName>,
    vault: &dyn Vault,
    legacy: &dyn LegacyEnv,
) -> Result<Resolution, ResolveError> {
    if let Some(name) = flag {
        return match vault.read(name) {
            Ok(Some(secret)) => Ok(Resolution {
                source: KeySource::Flag,
                name: Some(name.clone()),
                secret: Some(secret),
            }),
            Ok(None) => Err(ResolveError::Missing(name.clone())),
            Err(error) => Err(ResolveError::Unreadable(name.clone(), error)),
        };
    }
    if let Some(secret) = client_env {
        // Every program the user starts inherits HKCU\Environment, so a value equal to the
        // user variable came from there, not from the client. Skip it so the default key
        // still wins; both copies are zeroed when they drop.
        let inherited = legacy
            .read()
            .is_some_and(|stored| stored.expose() == secret.expose());
        if !inherited {
            return Ok(Resolution {
                source: KeySource::ClientEnv,
                name: None,
                secret: Some(secret),
            });
        }
    }
    if let Some(name) = default {
        if let Ok(Some(secret)) = vault.read(name) {
            return Ok(Resolution {
                source: KeySource::Default,
                name: Some(name.clone()),
                secret: Some(secret),
            });
        }
    }
    let secret = legacy.read();
    Ok(Resolution {
        source: if secret.is_some() {
            KeySource::Registry
        } else {
            KeySource::Unset
        },
        name: None,
        secret,
    })
}

pub fn client_env() -> Option<Secret> {
    env::var_os(VARIABLE).and_then(Secret::from_env)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::legacy::FakeLegacy;
    use crate::keys::vault::MemoryVault;

    fn name(text: &str) -> KeyName {
        KeyName::parse(text).unwrap()
    }

    fn secret(text: &str) -> Option<Secret> {
        Secret::from_input(text)
    }

    fn legacy(value: Option<&str>) -> FakeLegacy {
        let fake = FakeLegacy::default();
        *fake.value.borrow_mut() = value.map(str::to_owned);
        fake
    }

    fn summary(resolution: &Resolution) -> (KeySource, Option<&str>, Option<String>) {
        (
            resolution.source,
            resolution.name.as_ref().map(KeyName::as_str),
            resolution.secret.as_ref().map(Secret::tail),
        )
    }

    #[test]
    fn named_key_wins_over_everything() {
        let vault = MemoryVault::with(&[
            ("school", "gputw_live_flag1111"),
            ("main", "gputw_live_dflt2222"),
        ]);
        let resolution = resolve(
            Some(&name("school")),
            secret("gputw_live_envv3333"),
            Some(&name("main")),
            &vault,
            &legacy(Some("gputw_live_regg4444")),
        )
        .unwrap();
        assert_eq!(
            summary(&resolution),
            (KeySource::Flag, Some("school"), Some("1111".into()))
        );
    }

    #[test]
    fn missing_named_key_refuses_instead_of_falling_back() {
        let vault = MemoryVault::with(&[("main", "gputw_live_dflt2222")]);
        let error = resolve(
            Some(&name("school")),
            secret("gputw_live_envv3333"),
            Some(&name("main")),
            &vault,
            &legacy(None),
        )
        .err()
        .unwrap();
        assert!(
            matches!(error, ResolveError::Missing(ref missing) if missing.as_str() == "school")
        );
        assert!(error.to_string().contains("gputw-mcp-cli key add school"));
        vault.unavailable.set(true);
        assert!(matches!(
            resolve(Some(&name("main")), None, None, &vault, &legacy(None)),
            Err(ResolveError::Unreadable(..))
        ));
    }

    #[test]
    fn client_environment_comes_before_the_default_key() {
        let vault = MemoryVault::with(&[("main", "gputw_live_dflt2222")]);
        let resolution = resolve(
            None,
            secret("gputw_live_envv3333"),
            Some(&name("main")),
            &vault,
            &legacy(None),
        )
        .unwrap();
        assert_eq!(
            summary(&resolution),
            (KeySource::ClientEnv, None, Some("3333".into()))
        );
    }

    #[test]
    fn inherited_user_variable_does_not_hide_the_default_key() {
        // Windows hands HKCU\Environment to every program the user starts, so a client
        // GPUTW_API_KEY equal to the user variable was inherited, not set by the client.
        let vault = MemoryVault::with(&[("main", "gputw_live_dflt2222")]);
        let resolution = resolve(
            None,
            secret("gputw_live_regg4444"),
            Some(&name("main")),
            &vault,
            &legacy(Some("gputw_live_regg4444")),
        )
        .unwrap();
        assert_eq!(
            summary(&resolution),
            (KeySource::Default, Some("main"), Some("2222".into()))
        );
        let resolution = resolve(
            None,
            secret("gputw_live_regg4444"),
            None,
            &vault,
            &legacy(Some("gputw_live_regg4444")),
        )
        .unwrap();
        assert_eq!(
            summary(&resolution),
            (KeySource::Registry, None, Some("4444".into()))
        );
    }

    #[test]
    fn client_value_different_from_the_user_variable_stays_client_env() {
        let vault = MemoryVault::with(&[("main", "gputw_live_dflt2222")]);
        let resolution = resolve(
            None,
            secret("gputw_live_envv3333"),
            Some(&name("main")),
            &vault,
            &legacy(Some("gputw_live_regg4444")),
        )
        .unwrap();
        assert_eq!(
            summary(&resolution),
            (KeySource::ClientEnv, None, Some("3333".into()))
        );
    }

    #[test]
    fn default_key_comes_before_the_user_environment() {
        let vault = MemoryVault::with(&[("main", "gputw_live_dflt2222")]);
        let resolution = resolve(
            None,
            None,
            Some(&name("main")),
            &vault,
            &legacy(Some("gputw_live_regg4444")),
        )
        .unwrap();
        assert_eq!(
            summary(&resolution),
            (KeySource::Default, Some("main"), Some("2222".into()))
        );
    }

    #[test]
    fn unreadable_default_falls_back_to_the_user_environment() {
        let vault = MemoryVault::with(&[("main", "gputw_live_dflt2222")]);
        vault.unavailable.set(true);
        let resolution = resolve(
            None,
            None,
            Some(&name("main")),
            &vault,
            &legacy(Some("gputw_live_regg4444")),
        )
        .unwrap();
        assert_eq!(
            summary(&resolution),
            (KeySource::Registry, None, Some("4444".into()))
        );
    }

    #[test]
    fn nothing_configured_starts_without_a_key() {
        let vault = MemoryVault::default();
        let resolution = resolve(None, None, None, &vault, &legacy(None)).unwrap();
        assert_eq!(summary(&resolution), (KeySource::Unset, None, None));
    }

    #[test]
    fn sources_round_trip_through_text() {
        for source in KeySource::ALL {
            assert_eq!(KeySource::parse(source.as_str()), Some(source));
        }
    }
}
