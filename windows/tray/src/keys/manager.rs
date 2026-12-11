//! Key operations shared by the CLI, the manager window and `--stdio`.

use crate::clock::{Clock, Date};
use crate::data::DataDir;
use crate::instance;
use crate::keys::name::KeyName;
use crate::keys::probe::{Probe, Prober};
use crate::keys::secret::Secret;
use crate::keys::status::{self, KeyState};
use crate::keys::store::{KeyFile, KeyRecord, Reminder};
use crate::keys::vault::{self, Vault};
use crate::text::{fill, t};
use crate::win::{shared, wide, Handle};
use std::fmt;
use std::io;
use std::ptr::null;
use windows_sys::Win32::Foundation::{WAIT_ABANDONED, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows_sys::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};

pub const SESSION_PROBE_AGE: u64 = 60 * 60;
pub const DAILY_PROBE_AGE: u64 = 24 * 60 * 60;
/// Shown in place of the last four characters when Credential Manager cannot read a key.
pub const UNREADABLE_TAIL: &str = "????";
/// How long a `keys.json` update waits for another process to finish its own.
const LOCK_WAIT_MS: u32 = 10_000;

/// Serializes read-modify-write of `keys.json` across every `--stdio` process, the CLI and
/// the manager window. The mutex is recursive, so `update` may call `load` while holding it.
struct KeysLock(Handle);

impl KeysLock {
    fn acquire() -> io::Result<Self> {
        let name = wide(&format!("Local\\GPUtwMcp.Keys{}", instance::suffix()?));
        let mutex = shared(Handle::new(unsafe {
            CreateMutexW(null(), 0, name.as_ptr())
        })?)?;
        match unsafe { WaitForSingleObject(mutex.raw(), LOCK_WAIT_MS) } {
            WAIT_OBJECT_0 | WAIT_ABANDONED => Ok(Self(mutex)),
            WAIT_TIMEOUT => Err(io::Error::from(io::ErrorKind::TimedOut)),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

impl Drop for KeysLock {
    fn drop(&mut self) {
        unsafe { ReleaseMutex(self.0.raw()) };
    }
}

#[derive(Debug)]
pub enum KeyError {
    NotFound(KeyName),
    Exists(KeyName),
    Io(io::Error),
}

impl From<io::Error> for KeyError {
    fn from(error: io::Error) -> Self {
        KeyError::Io(error)
    }
}

impl fmt::Display for KeyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = t();
        match self {
            KeyError::NotFound(name) => {
                formatter.write_str(&fill(text.key_not_found, &[("name", name.as_str())]))
            }
            KeyError::Exists(name) => {
                formatter.write_str(&fill(text.key_exists, &[("name", name.as_str())]))
            }
            KeyError::Io(error) if vault::is_unavailable(error) => {
                formatter.write_str(text.vault_unavailable)
            }
            KeyError::Io(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for KeyError {}

pub struct KeyEntry {
    pub name: KeyName,
    pub is_default: bool,
    pub tail: String,
    pub expires: Option<Date>,
    pub state: KeyState,
    pub checked_at: Option<u64>,
}

pub struct NewKey {
    pub name: KeyName,
    pub secret: Secret,
    pub expires: Option<Date>,
    pub make_default: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionCheck {
    pub state: KeyState,
    pub reminder: Option<Reminder>,
    pub probed: Option<Probe>,
    pub expires: Option<Date>,
}

pub type CheckResult = Result<(KeyState, Option<Probe>), KeyError>;

pub struct KeyManager<'a> {
    pub vault: &'a dyn Vault,
    pub prober: &'a dyn Prober,
    pub clock: &'a dyn Clock,
    pub dir: &'a DataDir,
}

impl KeyManager<'_> {
    pub fn load(&self) -> io::Result<KeyFile> {
        let names = self.vault.names()?;
        let mut file = KeyFile::load(self.dir);
        // An empty Credential Manager next to a keys.json that lists keys usually means this
        // process cannot see the user's vault (for example a sandbox running as another
        // account). Drop the keys in memory only, so the default key, expiry dates and
        // reminder history survive.
        if !file.reconcile(&names) || names.is_empty() {
            return Ok(file);
        }
        let _lock = KeysLock::acquire()?;
        let mut file = KeyFile::load(self.dir);
        if file.reconcile(&names) {
            let _ = file.save(self.dir);
        }
        Ok(file)
    }

    /// The file to change and save. With an empty Credential Manager this is the file as
    /// stored, not reconciled, so a write does not drop the records `load` hides in memory.
    fn load_for_update(&self) -> io::Result<KeyFile> {
        let names = self.vault.names()?;
        let mut file = KeyFile::load(self.dir);
        if !names.is_empty() {
            file.reconcile(&names);
        }
        Ok(file)
    }

    /// Loads `keys.json`, applies `change` and saves the result, all under `KeysLock`.
    fn update<T>(
        &self,
        change: impl FnOnce(&mut KeyFile) -> Result<T, KeyError>,
    ) -> Result<T, KeyError> {
        let _lock = KeysLock::acquire()?;
        let mut file = self.load_for_update()?;
        let value = change(&mut file)?;
        file.save(self.dir)?;
        Ok(value)
    }

    fn not_found(name: &KeyName) -> KeyError {
        KeyError::NotFound(name.clone())
    }

    pub fn list(&self) -> io::Result<Vec<KeyEntry>> {
        let file = self.load()?;
        let today = self.clock.today();
        Ok(file
            .keys
            .iter()
            .map(|(name, record)| {
                // One unreadable credential must not hide the others, or block its removal.
                let tail = match self.vault.read(name) {
                    Ok(secret) => secret.map(|secret| secret.tail()).unwrap_or_default(),
                    Err(_) => UNREADABLE_TAIL.to_owned(),
                };
                KeyEntry {
                    name: name.clone(),
                    is_default: file.default.as_ref() == Some(name),
                    tail,
                    expires: record.expires,
                    state: status::state(record, today),
                    checked_at: record.checked_at,
                }
            })
            .collect())
    }

    pub fn exists(&self, name: &KeyName) -> io::Result<bool> {
        Ok(self.vault.read(name)?.is_some())
    }

    pub fn read_secret(&self, name: &KeyName) -> Result<Secret, KeyError> {
        self.vault.read(name)?.ok_or_else(|| Self::not_found(name))
    }

    pub fn probe(&self, secret: &Secret) -> Probe {
        self.prober.probe(secret)
    }

    pub fn save_key(
        &self,
        key: NewKey,
        probe: Option<Probe>,
        replace: bool,
    ) -> Result<(), KeyError> {
        self.update(|file| {
            let exists = self.exists(&key.name)?;
            if exists && !replace {
                return Err(KeyError::Exists(key.name.clone()));
            }
            if !exists && replace {
                return Err(KeyError::NotFound(key.name.clone()));
            }
            self.vault.write(&key.name, &key.secret)?;
            let verdict = probe.and_then(Probe::verdict);
            file.keys.insert(
                key.name.clone(),
                KeyRecord {
                    expires: key.expires,
                    checked_at: verdict.map(|_| self.clock.now()),
                    verdict,
                    reminders: Vec::new(),
                },
            );
            if key.make_default {
                file.default = Some(key.name.clone());
            }
            Ok(())
        })
    }

    pub fn rename(&self, old: &KeyName, new: &KeyName) -> Result<bool, KeyError> {
        let _lock = KeysLock::acquire()?;
        let mut file = self.load_for_update()?;
        if self.exists(new)? {
            return Err(KeyError::Exists(new.clone()));
        }
        let secret = self.read_secret(old)?;
        self.vault.write(new, &secret)?;
        if let Err(error) = self.vault.delete(old) {
            let _ = self.vault.delete(new);
            return Err(error.into());
        }
        let record = file.keys.remove(old).unwrap_or_default();
        file.keys.insert(new.clone(), record);
        let was_default = file.default.as_ref() == Some(old);
        if was_default {
            file.default = Some(new.clone());
        }
        if let Err(error) = file.save(self.dir) {
            // Put the credential back, so keys.json still describes it: otherwise the next
            // load would forget its default, expiry and reminders.
            if self.vault.write(old, &secret).is_ok() {
                let _ = self.vault.delete(new);
            }
            return Err(error.into());
        }
        Ok(was_default)
    }

    pub fn remove(&self, name: &KeyName) -> Result<bool, KeyError> {
        self.update(|file| {
            if !self.vault.delete(name)? {
                return Err(Self::not_found(name));
            }
            file.keys.remove(name);
            let was_default = file.default.as_ref() == Some(name);
            if was_default {
                file.default = None;
            }
            Ok(was_default)
        })
    }

    pub fn default_key(&self) -> io::Result<Option<KeyName>> {
        Ok(self.load()?.default)
    }

    pub fn set_default(&self, name: Option<&KeyName>) -> Result<(), KeyError> {
        self.update(|file| {
            if let Some(name) = name {
                if !file.keys.contains_key(name) {
                    return Err(Self::not_found(name));
                }
            }
            file.default = name.cloned();
            Ok(())
        })
    }

    pub fn set_expiry(&self, name: &KeyName, expires: Option<Date>) -> Result<(), KeyError> {
        self.update(|file| {
            let record = file
                .keys
                .get_mut(name)
                .ok_or_else(|| Self::not_found(name))?;
            record.expires = expires;
            record.reminders.clear();
            Ok(())
        })
    }

    /// Records the result of probing `secret`. The result is dropped when the key was
    /// rotated while the probe ran, so it never lands on a different secret.
    pub fn record_probe(
        &self,
        name: &KeyName,
        secret: &Secret,
        probe: Probe,
    ) -> Result<KeyState, KeyError> {
        self.update(|file| {
            let still_stored = self
                .vault
                .read(name)?
                .is_some_and(|stored| stored.expose() == secret.expose());
            let record = file
                .keys
                .get_mut(name)
                .ok_or_else(|| Self::not_found(name))?;
            if !still_stored {
                return Ok(status::state(record, self.clock.today()));
            }
            if let Some(verdict) = probe.verdict() {
                record.verdict = Some(verdict);
                record.checked_at = Some(self.clock.now());
            }
            Ok(status::state(record, self.clock.today()))
        })
    }

    pub fn check(&self, name: &KeyName, max_age: Option<u64>) -> CheckResult {
        let file = self.load()?;
        let record = file.keys.get(name).ok_or_else(|| Self::not_found(name))?;
        let due = max_age.is_none_or(|age| status::probe_due(record, self.clock.now(), age));
        if !due {
            return Ok((status::state(record, self.clock.today()), None));
        }
        let secret = self.read_secret(name)?;
        let probe = self.prober.probe(&secret);
        Ok((self.record_probe(name, &secret, probe)?, Some(probe)))
    }

    pub fn check_all(&self, max_age: Option<u64>) -> io::Result<Vec<(KeyName, CheckResult)>> {
        let names: Vec<KeyName> = self.load()?.keys.into_keys().collect();
        Ok(names
            .into_iter()
            .map(|name| {
                let result = self.check(&name, max_age);
                (name, result)
            })
            .collect())
    }

    /// Computes the state and any due reminder. Nothing is recorded here: the connection
    /// that shows the notice calls `claim_reminder`, and `release_reminder` if it could not.
    pub fn session_check(&self, name: &KeyName) -> Result<SessionCheck, KeyError> {
        let (state, probed) = self.check(name, Some(SESSION_PROBE_AGE))?;
        let file = self.load()?;
        let record = file.keys.get(name).ok_or_else(|| Self::not_found(name))?;
        Ok(SessionCheck {
            state,
            reminder: status::due_reminder(record, self.clock.today()),
            probed,
            expires: record.expires,
        })
    }

    /// Several connections can start together; the lock makes exactly one of them claim
    /// each reminder, so each reminder is shown once.
    pub fn claim_reminder(&self, name: &KeyName, stage: Reminder) -> Result<bool, KeyError> {
        self.update(|file| {
            let record = file
                .keys
                .get_mut(name)
                .ok_or_else(|| Self::not_found(name))?;
            if record.reminders.contains(&stage) {
                return Ok(false);
            }
            record.reminders.push(stage);
            Ok(true)
        })
    }

    pub fn release_reminder(&self, name: &KeyName, stage: Reminder) -> Result<(), KeyError> {
        self.update(|file| {
            if let Some(record) = file.keys.get_mut(name) {
                record.reminders.retain(|recorded| *recorded != stage);
            }
            Ok(())
        })
    }

    pub fn import(
        &self,
        secret: Secret,
        name: KeyName,
        probe: Option<Probe>,
    ) -> Result<bool, KeyError> {
        let make_default = self.load()?.default.is_none();
        self.save_key(
            NewKey {
                name,
                secret,
                expires: None,
                make_default,
            },
            probe,
            false,
        )?;
        Ok(make_default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::FixedClock;
    use crate::data::TestDir;
    use crate::keys::probe::FixedProber;
    use crate::keys::store::Verdict;
    use crate::keys::vault::MemoryVault;

    struct Fixture {
        vault: MemoryVault,
        prober: FixedProber,
        clock: FixedClock,
        dir: TestDir,
    }

    impl Fixture {
        fn create() -> Self {
            Self {
                vault: MemoryVault::default(),
                prober: FixedProber::returning(Probe::Valid),
                clock: FixedClock::at(Date::new(2026, 12, 8).unwrap()),
                dir: TestDir::create(),
            }
        }

        fn manager(&self) -> KeyManager<'_> {
            KeyManager {
                vault: &self.vault,
                prober: &self.prober,
                clock: &self.clock,
                dir: &self.dir.dir,
            }
        }
    }

    fn name(text: &str) -> KeyName {
        KeyName::parse(text).unwrap()
    }

    fn new_key(key: &str, secret: &str) -> NewKey {
        NewKey {
            name: name(key),
            secret: Secret::from_input(secret).unwrap(),
            expires: None,
            make_default: false,
        }
    }

    #[test]
    fn added_keys_are_listed_with_only_their_tail() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        manager
            .save_key(
                new_key("school", "gputw_live_aaaa1111"),
                Some(Probe::Valid),
                false,
            )
            .unwrap();
        manager
            .save_key(new_key("lab", "gputw_live_bbbb2222"), None, false)
            .unwrap();
        let entries = manager.list().unwrap();
        let summary: Vec<(&str, &str, KeyState)> = entries
            .iter()
            .map(|entry| (entry.name.as_str(), entry.tail.as_str(), entry.state))
            .collect();
        assert_eq!(
            summary,
            [
                ("lab", "2222", KeyState::Unchecked),
                ("school", "1111", KeyState::Valid)
            ]
        );
    }

    #[test]
    fn add_refuses_existing_names_and_rotate_requires_one() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        manager
            .save_key(new_key("school", "gputw_live_aaaa1111"), None, false)
            .unwrap();
        assert!(matches!(
            manager.save_key(new_key("school", "gputw_live_cccc3333"), None, false),
            Err(KeyError::Exists(_))
        ));
        assert!(matches!(
            manager.save_key(new_key("other", "gputw_live_cccc3333"), None, true),
            Err(KeyError::NotFound(_))
        ));
    }

    #[test]
    fn rotation_replaces_the_key_and_resets_its_history() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let mut first = new_key("school", "gputw_live_aaaa1111");
        first.expires = Date::parse("2026-12-10");
        first.make_default = true;
        manager
            .save_key(first, Some(Probe::Rejected), false)
            .unwrap();
        assert!(manager
            .claim_reminder(&name("school"), Reminder::Days3)
            .unwrap());
        manager
            .save_key(
                new_key("school", "gputw_live_dddd4444"),
                Some(Probe::Valid),
                true,
            )
            .unwrap();
        let file = manager.load().unwrap();
        let record = &file.keys[&name("school")];
        assert_eq!(record.expires, None);
        assert!(record.reminders.is_empty());
        assert_eq!(file.default, Some(name("school")));
        assert_eq!(manager.read_secret(&name("school")).unwrap().tail(), "4444");
    }

    #[test]
    fn rename_moves_the_secret_record_and_default() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let mut key = new_key("school", "gputw_live_aaaa1111");
        key.make_default = true;
        manager.save_key(key, Some(Probe::Valid), false).unwrap();
        assert!(manager.rename(&name("school"), &name("campus")).unwrap());
        assert!(!manager.exists(&name("school")).unwrap());
        assert_eq!(manager.default_key().unwrap(), Some(name("campus")));
        assert_eq!(manager.list().unwrap()[0].state, KeyState::Valid);
        manager
            .save_key(new_key("lab", "gputw_live_bbbb2222"), None, false)
            .unwrap();
        assert!(matches!(
            manager.rename(&name("campus"), &name("lab")),
            Err(KeyError::Exists(_))
        ));
    }

    #[test]
    fn removing_the_default_key_clears_the_default() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let mut key = new_key("school", "gputw_live_aaaa1111");
        key.make_default = true;
        manager.save_key(key, None, false).unwrap();
        assert!(manager.remove(&name("school")).unwrap());
        assert_eq!(manager.default_key().unwrap(), None);
        assert!(matches!(
            manager.remove(&name("school")),
            Err(KeyError::NotFound(_))
        ));
        assert!(matches!(
            manager.set_default(Some(&name("school"))),
            Err(KeyError::NotFound(_))
        ));
    }

    #[test]
    fn checks_respect_the_maximum_age() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        manager
            .save_key(new_key("school", "gputw_live_aaaa1111"), None, false)
            .unwrap();
        assert_eq!(
            manager
                .check(&name("school"), Some(SESSION_PROBE_AGE))
                .unwrap(),
            (KeyState::Valid, Some(Probe::Valid))
        );
        assert_eq!(
            manager
                .check(&name("school"), Some(SESSION_PROBE_AGE))
                .unwrap(),
            (KeyState::Valid, None)
        );
        fixture.prober.result.set(Probe::Unreachable);
        assert_eq!(
            manager.check(&name("school"), None).unwrap(),
            (KeyState::Valid, Some(Probe::Unreachable))
        );
        fixture.prober.result.set(Probe::Rejected);
        fixture
            .clock
            .now
            .set(fixture.clock.now.get() + SESSION_PROBE_AGE);
        assert_eq!(
            manager
                .check(&name("school"), Some(SESSION_PROBE_AGE))
                .unwrap()
                .0,
            KeyState::Rejected
        );
        assert_eq!(fixture.prober.calls.get(), 3);
    }

    #[test]
    fn reminders_are_claimed_once_and_released_when_undelivered() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let school = name("school");
        let mut key = new_key("school", "gputw_live_aaaa1111");
        key.expires = Date::parse("2026-12-11");
        manager.save_key(key, Some(Probe::Valid), false).unwrap();
        let first = manager.session_check(&school).unwrap();
        assert_eq!(first.state, KeyState::Expiring(3));
        assert_eq!(first.reminder, Some(Reminder::Days3));
        assert_eq!(first.expires, Date::parse("2026-12-11"));
        // Checking alone records nothing; only the connection that shows the notice claims it.
        assert_eq!(
            manager.session_check(&school).unwrap().reminder,
            Some(Reminder::Days3)
        );
        assert!(manager.claim_reminder(&school, Reminder::Days3).unwrap());
        assert!(!manager.claim_reminder(&school, Reminder::Days3).unwrap());
        assert_eq!(manager.session_check(&school).unwrap().reminder, None);
        manager.release_reminder(&school, Reminder::Days3).unwrap();
        assert_eq!(
            manager.session_check(&school).unwrap().reminder,
            Some(Reminder::Days3)
        );
    }

    #[test]
    fn keys_missing_from_credential_manager_disappear() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        manager
            .save_key(new_key("school", "gputw_live_aaaa1111"), None, false)
            .unwrap();
        manager
            .save_key(new_key("lab", "gputw_live_bbbb2222"), None, false)
            .unwrap();
        manager.set_default(Some(&name("school"))).unwrap();
        fixture.vault.keys.borrow_mut().remove(&name("school"));
        let names: Vec<KeyName> = manager
            .list()
            .unwrap()
            .into_iter()
            .map(|entry| entry.name)
            .collect();
        assert_eq!(names, [name("lab")]);
        assert_eq!(manager.default_key().unwrap(), None);
        assert_eq!(KeyFile::load(&fixture.dir.dir).default, None);
    }

    #[test]
    fn empty_credential_manager_does_not_rewrite_keys_json() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let mut key = new_key("school", "gputw_live_aaaa1111");
        key.make_default = true;
        key.expires = Date::parse("2027-01-31");
        manager.save_key(key, Some(Probe::Valid), false).unwrap();
        let saved = std::mem::take(&mut *fixture.vault.keys.borrow_mut());
        assert!(manager.list().unwrap().is_empty());
        assert_eq!(manager.default_key().unwrap(), None);
        *fixture.vault.keys.borrow_mut() = saved;
        assert_eq!(manager.default_key().unwrap(), Some(name("school")));
        assert_eq!(
            manager.list().unwrap()[0].expires,
            Date::parse("2027-01-31")
        );
    }

    #[test]
    fn writes_with_an_empty_credential_manager_keep_the_records_on_disk() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let mut key = new_key("school", "gputw_live_test_0001");
        key.make_default = true;
        key.expires = Date::parse("2027-01-31");
        manager.save_key(key, Some(Probe::Valid), false).unwrap();
        assert!(manager
            .claim_reminder(&name("school"), Reminder::Days14)
            .unwrap());
        let saved = std::mem::take(&mut *fixture.vault.keys.borrow_mut());
        manager
            .save_key(new_key("other", "gputw_live_test_0002"), None, false)
            .unwrap();
        let file = KeyFile::load(&fixture.dir.dir);
        assert_eq!(file.default, Some(name("school")));
        assert_eq!(
            file.keys[&name("school")].expires,
            Date::parse("2027-01-31")
        );
        assert_eq!(file.keys[&name("school")].reminders, [Reminder::Days14]);
        assert!(file.keys.contains_key(&name("other")));
        fixture.vault.keys.borrow_mut().clear();
        manager.set_default(None).unwrap();
        let file = KeyFile::load(&fixture.dir.dir);
        assert_eq!(file.default, None);
        assert_eq!(
            file.keys[&name("school")].expires,
            Date::parse("2027-01-31")
        );
        assert_eq!(file.keys[&name("school")].verdict, Some(Verdict::Valid));
        *fixture.vault.keys.borrow_mut() = saved;
        assert_eq!(
            manager.list().unwrap()[0].expires,
            Date::parse("2027-01-31")
        );
    }

    #[test]
    fn a_probe_of_a_replaced_secret_is_not_recorded() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let school = name("school");
        manager
            .save_key(new_key("school", "gputw_live_test_0001"), None, false)
            .unwrap();
        let old = manager.read_secret(&school).unwrap();
        manager
            .save_key(
                new_key("school", "gputw_live_test_0002"),
                Some(Probe::Valid),
                true,
            )
            .unwrap();
        assert_eq!(
            manager
                .record_probe(&school, &old, Probe::Rejected)
                .unwrap(),
            KeyState::Valid
        );
        assert_eq!(manager.list().unwrap()[0].state, KeyState::Valid);
        let new = manager.read_secret(&school).unwrap();
        assert_eq!(
            manager
                .record_probe(&school, &new, Probe::Rejected)
                .unwrap(),
            KeyState::Rejected
        );
    }

    #[test]
    fn a_failed_rename_leaves_the_key_where_it_was() {
        use std::os::windows::fs::OpenOptionsExt;
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let mut key = new_key("school", "gputw_live_test_0001");
        key.make_default = true;
        key.expires = Date::parse("2027-01-31");
        manager.save_key(key, Some(Probe::Valid), false).unwrap();
        let lock = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(fixture.dir.dir.root().join(crate::keys::store::FILE))
            .unwrap();
        assert!(manager.rename(&name("school"), &name("campus")).is_err());
        drop(lock);
        assert_eq!(fixture.vault.names().unwrap(), [name("school")]);
        let file = manager.load().unwrap();
        assert_eq!(file.default, Some(name("school")));
        assert_eq!(
            file.keys[&name("school")].expires,
            Date::parse("2027-01-31")
        );
    }

    #[test]
    fn an_unreadable_credential_is_still_listed() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        manager
            .save_key(new_key("school", "gputw_live_test_0001"), None, false)
            .unwrap();
        manager
            .save_key(new_key("lab", "gputw_live_test_0002"), None, false)
            .unwrap();
        fixture.vault.unreadable.borrow_mut().push(name("lab"));
        let entries = manager.list().unwrap();
        let summary: Vec<(&str, &str)> = entries
            .iter()
            .map(|entry| (entry.name.as_str(), entry.tail.as_str()))
            .collect();
        assert_eq!(summary, [("lab", UNREADABLE_TAIL), ("school", "0001")]);
        assert!(!manager.remove(&name("lab")).unwrap());
        assert_eq!(manager.list().unwrap().len(), 1);
    }

    #[test]
    fn import_becomes_the_default_only_when_none_is_set() {
        let fixture = Fixture::create();
        let manager = fixture.manager();
        let secret = Secret::from_input("gputw_live_eeee5555").unwrap();
        assert!(manager.import(secret, name("imported"), None).unwrap());
        let other = Secret::from_input("gputw_live_ffff6666").unwrap();
        assert!(!manager.import(other, name("second"), None).unwrap());
    }

    #[test]
    fn unavailable_vault_is_reported_in_plain_words() {
        let fixture = Fixture::create();
        fixture.vault.unavailable.set(true);
        let error = fixture.manager().read_secret(&name("school")).unwrap_err();
        assert_eq!(error.to_string(), t().vault_unavailable);
    }
}
