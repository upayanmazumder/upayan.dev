use std::{
    env, fs,
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};

const MAX_GAP_SECONDS: u64 = 300;

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Activity {
    pub workspace: String,
    pub file: String,
    pub active_seconds: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_active_at: Option<u64>,
    #[serde(default)]
    pub is_active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
struct Session {
    workspace: String,
    file: String,
    session_start: u64,
    last_active_at: u64,
    #[serde(default)]
    repo: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct Observation {
    workspace: String,
    file: String,
    repo: Option<String>,
}

fn safe_name(path: &str) -> Option<String> {
    let name = Path::new(path).file_name()?.to_str()?;
    if name.is_empty()
        || name.starts_with('.')
        || name.len() > 128
        || name
            .chars()
            .any(|ch| ch.is_control() || ch == '/' || ch == '\\')
    {
        return None;
    }
    Some(name.to_owned())
}

/// Shown instead of a file name while the git diff view is the active tab.
pub const REVIEWING_CHANGES: &str = "Reviewing changes";

/// Shown while a markdown preview is the active tab. It has no editor row, so no file name.
pub const PREVIEWING_MARKDOWN: &str = "Previewing markdown";

/// Shown when the newest workspace has no tab Zed saved (a freshly opened folder), or its
/// active tab is a kind this client does not name.
pub const BROWSING_PROJECT: &str = "Browsing project";

/// Shown while the active tab is a hidden file (a name that starts with a dot).
pub const HIDDEN_FILE: &str = "Editing a hidden file";

fn label_for_kind(kind: Option<&str>) -> &'static str {
    match kind {
        Some("ProjectDiff" | "UnstagedDiff" | "StagedDiff") => REVIEWING_CHANGES,
        Some("MarkdownPreviewView") => PREVIEWING_MARKDOWN,
        _ => BROWSING_PROJECT,
    }
}

fn detect_github_repo(dir: &Path) -> Option<String> {
    let git_entry = dir.join(".git");
    let mut config_path = git_entry.join("config");
    if git_entry.is_file() {
        #[allow(clippy::collapsible_if)]
        if let Ok(content) = fs::read_to_string(&git_entry) {
            for line in content.lines() {
                if let Some(target) = line.strip_prefix("gitdir:") {
                    let target_path = target.trim();
                    let resolved = if Path::new(target_path).is_absolute() {
                        PathBuf::from(target_path)
                    } else {
                        dir.join(target_path)
                    };
                    config_path = resolved.join("config");
                    break;
                }
            }
        }
    }
    let config = fs::read_to_string(config_path).ok()?;
    parse_github_slug(&config)
}

fn parse_github_slug(config: &str) -> Option<String> {
    for line in config.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("url = ") {
            let url = rest.trim();
            let path_part = if let Some(p) = url
                .strip_prefix("https://github.com/")
                .or_else(|| url.strip_prefix("http://github.com/"))
                .or_else(|| url.strip_prefix("git@github.com:"))
                .or_else(|| url.strip_prefix("ssh://git@github.com/"))
            {
                p.trim_end_matches(".git").trim_matches('/')
            } else {
                continue;
            };
            let parts: Vec<&str> = path_part.split('/').collect();
            if parts.len() == 2 {
                let owner = parts[0];
                let repo = parts[1];
                let valid = |s: &str| {
                    !s.is_empty()
                        && s.len() <= 100
                        && s.chars().all(|ch| {
                            ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.'
                        })
                };
                if valid(owner) && valid(repo) {
                    return Some(format!("{owner}/{repo}"));
                }
            }
        }
    }
    None
}
fn zed_process_running() -> bool {
    // Zed keeps its workspace open when the screen is locked or another app has focus.
    let Ok(entries) = fs::read_dir("/proc") else {
        return false;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name
            .to_str()
            .is_some_and(|s| s.bytes().all(|b| b.is_ascii_digit()))
        {
            let comm_path = entry.path().join("comm");
            if let Ok(comm) = fs::read_to_string(comm_path) {
                let trimmed = comm.trim();
                if trimmed == "zed-editor" || trimmed == "zed" {
                    return true;
                }
            }
        }
    }
    false
}

fn sample(connection: &Connection, now: u64, allowed: &[PathBuf]) -> Option<Observation> {
    sample_inner(connection, now, allowed, zed_process_running())
}

fn sample_inner(
    connection: &Connection,
    now: u64,
    allowed: &[PathBuf],
    running: bool,
) -> Option<Observation> {
    // Zed's private database schema can change. A failed query means no activity.
    // Select the newest workspace open in Zed's current session (`kv_store.session_id`).
    // Closed windows and windows from older sessions keep a NULL or stale `session_id`.
    // Remote or not, check its exact path against the allowlist: focus on a remote or
    // private workspace must not report an older public one.
    let (workspace, local, path, saved_at, kind): (
        String,
        bool,
        Option<Vec<u8>>,
        i64,
        Option<String>,
    ) = connection
        .query_row(
            "WITH current_workspace AS (
                 SELECT workspace_id, paths, remote_connection_id, timestamp FROM workspaces
                 WHERE session_id = (SELECT value FROM kv_store WHERE key = 'session_id')
                 ORDER BY timestamp DESC LIMIT 1
             )
             SELECT w.paths, w.remote_connection_id IS NULL, e.path,
                    CAST(strftime('%s', w.timestamp) AS INTEGER), i.kind
             FROM current_workspace w
             LEFT JOIN panes p ON p.workspace_id = w.workspace_id
             LEFT JOIN items i ON i.workspace_id = p.workspace_id AND i.pane_id = p.pane_id AND i.active = 1
             LEFT JOIN editors e ON e.workspace_id = i.workspace_id AND e.item_id = i.item_id
             -- Zed split the git diff view into staged and unstaged tabs after `ProjectDiff`.
             -- A workspace with no usable tab still returns one row, so it is not skipped.
             -- Focus can sit in a dock (terminal, agent), leaving no active pane; prefer a
             -- usable tab, then the focused pane, then a real file over the diff view.
             ORDER BY (e.path IS NOT NULL OR i.kind IN ('ProjectDiff', 'UnstagedDiff', 'StagedDiff')) DESC,
                      p.active DESC, e.path IS NULL, p.pane_id LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
        )
        .ok()?;
    let saved_at = u64::try_from(saved_at).ok()?;
    // The database timestamp tracks workspace changes, not whether Zed remains open.
    if !running || !local || saved_at > now.saturating_add(30) {
        return None;
    }
    // An allowlisted directory covers itself and every workspace below it (component-wise).
    if !allowed
        .iter()
        .any(|dir| Path::new(&workspace).starts_with(dir))
    {
        return None;
    }
    let workspace_name = safe_name(&workspace)?;
    let repo = detect_github_repo(Path::new(&workspace));
    let Some(path) = path else {
        return Some(Observation {
            workspace: workspace_name,
            file: label_for_kind(kind.as_deref()).to_owned(),
            repo,
        });
    };
    let file = match std::str::from_utf8(&path) {
        Ok(file_path) if Path::new(file_path).starts_with(&workspace) => {
            if let Some(name) = safe_name(file_path) {
                name
            } else if Path::new(file_path)
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with('.'))
            {
                HIDDEN_FILE.to_owned()
            } else {
                BROWSING_PROJECT.to_owned()
            }
        }
        _ => BROWSING_PROJECT.to_owned(),
    };
    Some(Observation {
        workspace: workspace_name,
        file,
        repo,
    })
}

fn state_path() -> Option<PathBuf> {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))?;
    Some(base.join("upayan-pc/zed.json"))
}

fn update_session(path: &Path, observation: Option<Observation>, now: u64) -> Option<Activity> {
    let old = fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Session>(&bytes).ok());

    match observation {
        Some(current) => {
            // Actively editing. Keep the continuous session start timestamp across files and
            // workspaces if active within MAX_GAP_SECONDS.
            let session_start = match &old {
                Some(prev)
                    if now >= prev.last_active_at
                        && now - prev.last_active_at <= MAX_GAP_SECONDS =>
                {
                    prev.session_start
                }
                _ => now,
            };

            let session = Session {
                workspace: current.workspace.clone(),
                file: current.file.clone(),
                session_start,
                last_active_at: now,
                repo: current.repo.clone(),
            };

            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).ok()?;
                fs::set_permissions(parent, std::os::unix::fs::PermissionsExt::from_mode(0o700))
                    .ok()?;
            }
            let temporary = path.with_extension("tmp");
            if let Ok(bytes) = serde_json::to_vec(&session) {
                let mut options = fs::OpenOptions::new();
                options.write(true).create(true).truncate(true).mode(0o600);
                if let Ok(mut handle) = options.open(&temporary) {
                    use std::io::Write;
                    let _ = handle.write_all(&bytes);
                    let _ = fs::rename(temporary, path);
                }
            }

            Some(Activity {
                workspace: current.workspace,
                file: current.file,
                active_seconds: now.saturating_sub(session_start),
                last_active_at: Some(now),
                is_active: true,
                repo: current.repo,
            })
        }
        None => {
            // Stepped away, closed editor, or idle for > 5 min.
            // Keep the last session so the website can show "Last active" rather than a blank offline state.
            let prev = old?;
            Some(Activity {
                workspace: prev.workspace,
                file: prev.file,
                active_seconds: prev.last_active_at.saturating_sub(prev.session_start),
                last_active_at: Some(prev.last_active_at),
                is_active: false,
                repo: prev.repo,
            })
        }
    }
}

pub fn collect() -> Option<Activity> {
    let paths = env::var_os("ZED_PUBLIC_WORKSPACES")?;
    let allowed: Vec<PathBuf> = env::split_paths(&paths)
        .filter(|path| path.is_absolute() && path.is_dir())
        .collect();
    if allowed.is_empty() {
        return None;
    }
    let home = env::var_os("HOME")?;
    let db = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(home).join(".local/share"))
        .join("zed/db/0-stable/db.sqlite");
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let state = state_path()?;
    let observation = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .ok()
        .and_then(|connection| sample(&connection, now, &allowed));
    update_session(&state, observation, now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;

    fn zed_db() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("CREATE TABLE workspaces (workspace_id INTEGER, paths TEXT, timestamp TEXT, remote_connection_id INTEGER, session_id TEXT DEFAULT 's1');
            CREATE TABLE panes (workspace_id INTEGER, pane_id INTEGER, active INTEGER);
            CREATE TABLE items (workspace_id INTEGER, pane_id INTEGER, item_id INTEGER, active INTEGER, kind TEXT DEFAULT 'Editor');
            CREATE TABLE editors (workspace_id INTEGER, item_id INTEGER, path BLOB);
            CREATE TABLE kv_store (key TEXT PRIMARY KEY, value TEXT);
            INSERT INTO kv_store VALUES ('session_id', 's1');").unwrap();
        connection
    }

    #[test]
    fn ignores_workspaces_outside_the_current_session() {
        let connection = zed_db();
        connection.execute_batch("INSERT INTO workspaces (workspace_id, paths, timestamp, remote_connection_id) VALUES (1, '/work/site', datetime(900, 'unixepoch'), NULL);
            INSERT INTO workspaces (workspace_id, paths, timestamp, remote_connection_id, session_id) VALUES (2, '/work/old', datetime(1000, 'unixepoch'), NULL, NULL);
            INSERT INTO workspaces (workspace_id, paths, timestamp, remote_connection_id, session_id) VALUES (3, '/work/stale', datetime(1000, 'unixepoch'), NULL, 's0');").unwrap();
        let allowed = [PathBuf::from("/work")];
        assert_eq!(
            sample_inner(&connection, 1000, &allowed, true),
            Some(Observation {
                workspace: "site".into(),
                file: BROWSING_PROJECT.into(),
                repo: None,
            })
        );
        connection.execute("DELETE FROM kv_store", []).unwrap();
        assert_eq!(sample_inner(&connection, 1000, &allowed, true), None);
    }

    #[test]
    fn reports_open_workspace_without_an_active_tab() {
        let connection = zed_db();
        connection.execute_batch("INSERT INTO workspaces (workspace_id, paths, timestamp, remote_connection_id) VALUES (1, '/work/site', datetime(1000, 'unixepoch'), NULL);
            INSERT INTO workspaces (workspace_id, paths, timestamp, remote_connection_id) VALUES (2, '/work/private', datetime(900, 'unixepoch'), NULL);").unwrap();
        let allowed = [PathBuf::from("/work/site")];
        let browsing = Some(Observation {
            workspace: "site".into(),
            file: BROWSING_PROJECT.into(),
            repo: None,
        });
        // No pane at all.
        assert_eq!(sample_inner(&connection, 1000, &allowed, true), browsing);
        // A pane with no saved tab, as Zed stores a freshly opened folder.
        connection
            .execute("INSERT INTO panes VALUES (1, 1, 1)", [])
            .unwrap();
        assert_eq!(sample_inner(&connection, 1000, &allowed, true), browsing);
        // An active tab of a kind the client does not name.
        connection
            .execute("INSERT INTO items VALUES (1, 1, 5, 1, 'TerminalView')", [])
            .unwrap();
        assert_eq!(sample_inner(&connection, 1000, &allowed, true), browsing);
        // A markdown preview gets its own label.
        connection
            .execute(
                "UPDATE items SET kind = 'MarkdownPreviewView' WHERE item_id = 5",
                [],
            )
            .unwrap();
        assert_eq!(
            sample_inner(&connection, 1000, &allowed, true),
            Some(Observation {
                workspace: "site".into(),
                file: PREVIEWING_MARKDOWN.into(),
                repo: None,
            })
        );
        connection
            .execute(
                "UPDATE items SET kind = 'TerminalView' WHERE item_id = 5",
                [],
            )
            .unwrap();
        // Zed closed: nothing is reported.
        assert_eq!(sample_inner(&connection, 1000, &allowed, false), None);
        // A newer private workspace in focus stays hidden, and hides the older public one.
        connection
            .execute("UPDATE workspaces SET timestamp = datetime(800, 'unixepoch') WHERE workspace_id = 1", [])
            .unwrap();
        assert_eq!(sample_inner(&connection, 1000, &allowed, true), None);
    }

    #[test]
    fn parses_github_slugs() {
        assert_eq!(
            parse_github_slug("url = https://github.com/upayanmazumder/upayan.dev.git\n"),
            Some("upayanmazumder/upayan.dev".into())
        );
        assert_eq!(
            parse_github_slug("url = git@github.com:797th/AI_Blog_Agent.git\n"),
            Some("797th/AI_Blog_Agent".into())
        );
        assert_eq!(
            parse_github_slug("url = https://gitlab.com/other/repo.git\n"),
            None
        );
    }

    #[test]
    fn reads_only_recent_allowlisted_active_file() {
        let connection = zed_db();
        connection.execute("INSERT INTO workspaces (workspace_id, paths, timestamp, remote_connection_id) VALUES (1, '/work/site', datetime(1000, 'unixepoch'), NULL)", []).unwrap();
        connection
            .execute("INSERT INTO panes VALUES (1, 1, 1)", [])
            .unwrap();
        connection
            .execute(
                "INSERT INTO items (workspace_id, pane_id, item_id, active) VALUES (1, 1, 1, 1)",
                [],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO editors VALUES (1, 1, ?1)",
                params![b"/work/site/src/main.rs"],
            )
            .unwrap();
        let obs = |f: &str| {
            Some(Observation {
                workspace: "site".into(),
                file: f.into(),
                repo: None,
            })
        };
        let test_sample = |now, path: &str| {
            let allowed = [PathBuf::from(path)];
            sample_inner(&connection, now, &allowed, true)
        };
        assert_eq!(test_sample(1000, "/work/site"), obs("main.rs"));
        assert_eq!(test_sample(1000 + 86_400, "/work/site"), obs("main.rs"));
        assert_eq!(
            sample_inner(&connection, 1001, &[PathBuf::from("/work/site")], false),
            None
        );
        assert_eq!(test_sample(1000, "/work/other"), None);
        assert_eq!(test_sample(1000, "/work"), obs("main.rs"));
        assert_eq!(test_sample(1000, "/wo"), None);
        connection
            .execute("UPDATE panes SET active = 0", [])
            .unwrap();
        assert_eq!(test_sample(1000, "/work/site"), obs("main.rs"));
        connection
            .execute("UPDATE editors SET path = ?1", params![b"/work/site/.env"])
            .unwrap();
        assert_eq!(test_sample(1000, "/work/site"), obs(HIDDEN_FILE));
        connection
            .execute(
                "UPDATE editors SET path = ?1",
                params![b"/elsewhere/notes.txt"],
            )
            .unwrap();
        assert_eq!(test_sample(1000, "/work/site"), obs(BROWSING_PROJECT));
        connection
            .execute(
                "UPDATE editors SET path = ?1",
                params![b"/work/site/src/main.rs"],
            )
            .unwrap();
        // The git diff view is the active tab: report the workspace, not a stale file.
        connection
            .execute("UPDATE items SET active = 0", [])
            .unwrap();
        connection
            .execute("INSERT INTO items VALUES (1, 1, 9, 1, 'ProjectDiff')", [])
            .unwrap();
        assert_eq!(test_sample(1000, "/work/site"), obs(REVIEWING_CHANGES));
        // Newer Zed names the diff tabs by what they show.
        for kind in ["UnstagedDiff", "StagedDiff"] {
            connection
                .execute(
                    "UPDATE items SET kind = ?1 WHERE item_id = 9",
                    params![kind],
                )
                .unwrap();
            assert_eq!(test_sample(1000, "/work/site"), obs(REVIEWING_CHANGES));
        }
        // A remote workspace in focus hides the older local one, even when its path is allowlisted.
        connection
            .execute(
                "INSERT INTO workspaces (workspace_id, paths, timestamp, remote_connection_id) VALUES (3, '/work/site', datetime(1001, 'unixepoch'), 7)",
                [],
            )
            .unwrap();
        connection
            .execute("INSERT INTO panes VALUES (3, 3, 1)", [])
            .unwrap();
        connection
            .execute(
                "INSERT INTO items (workspace_id, pane_id, item_id, active) VALUES (3, 3, 3, 1)",
                [],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO editors VALUES (3, 3, ?1)",
                params![b"/work/site/src/lib.rs"],
            )
            .unwrap();
        assert_eq!(test_sample(1002, "/work/site"), None);
        connection
            .execute("DELETE FROM workspaces WHERE workspace_id = 3", [])
            .unwrap();
        connection
            .execute(
                "INSERT INTO workspaces (workspace_id, paths, timestamp, remote_connection_id) VALUES (2, '/work/private', datetime(1001, 'unixepoch'), NULL)",
                [],
            )
            .unwrap();
        connection
            .execute("INSERT INTO panes VALUES (2, 2, 1)", [])
            .unwrap();
        connection
            .execute(
                "INSERT INTO items (workspace_id, pane_id, item_id, active) VALUES (2, 2, 2, 1)",
                [],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO editors VALUES (2, 2, ?1)",
                params![b"/work/private/key.txt"],
            )
            .unwrap();
        assert_eq!(test_sample(1002, "/work/site"), None);
    }

    #[test]
    fn session_duration_accumulates_across_files_and_preserves_last_active() {
        let dir = env::temp_dir().join(format!(
            "zed-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let state = dir.join("zed.json");
        let obs = |f: &str| {
            Some(Observation {
                workspace: "site".into(),
                file: f.into(),
                repo: Some("owner/repo".into()),
            })
        };

        // First file opened: session starts at 1000
        let first = update_session(&state, obs("main.rs"), 1000).unwrap();
        assert_eq!(first.active_seconds, 0);
        assert!(first.is_active);
        assert_eq!(first.repo.as_deref(), Some("owner/repo"));

        // Still editing 60s later: session duration is 60s
        let second = update_session(&state, obs("main.rs"), 1060).unwrap();
        assert_eq!(second.active_seconds, 60);
        assert!(second.is_active);

        // User switches to lib.rs 30s later: session CONTINUES (active_seconds = 90s)
        let switched = update_session(&state, obs("lib.rs"), 1090).unwrap();
        assert_eq!(switched.file, "lib.rs");
        assert_eq!(switched.active_seconds, 90);
        assert!(switched.is_active);

        // User closes editor or steps away (observation is None) 60s later:
        // State is NOT wiped. It reports the last active session with is_active: false!
        let inactive = update_session(&state, None, 1150).unwrap();
        assert_eq!(inactive.file, "lib.rs");
        assert_eq!(inactive.active_seconds, 90);
        assert!(!inactive.is_active);
        assert_eq!(inactive.last_active_at, Some(1090));

        // A new session after a gap > MAX_GAP_SECONDS (300s): starts at 1500
        let restart = update_session(&state, obs("main.rs"), 1500).unwrap();
        assert_eq!(restart.active_seconds, 0);
        assert!(restart.is_active);
        // A long-running editor session must not freeze at 24 hours.
        let long_session = Session {
            workspace: "site".into(),
            file: "main.rs".into(),
            session_start: 1500,
            last_active_at: 1500 + 86_400,
            repo: Some("owner/repo".into()),
        };
        fs::write(&state, serde_json::to_vec(&long_session).unwrap()).unwrap();
        let continued = update_session(&state, obs("main.rs"), 1500 + 86_410).unwrap();
        assert_eq!(continued.active_seconds, 86_410);
        assert!(continued.is_active);
        fs::remove_dir_all(dir).unwrap();
    }
}
