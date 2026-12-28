//! Launch at login through a per-user LaunchAgent
//! (~/Library/LaunchAgents/com.supernotch.desktop.plist).
//! Unlike `SMAppService`, this works for apps without a Developer ID.

use std::{env, fs, path::PathBuf};

const LABEL: &str = "com.supernotch.desktop";

fn plist_path() -> Option<PathBuf> {
    env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join("Library/LaunchAgents")
            .join(format!("{LABEL}.plist"))
    })
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Turns launch at login on or off. When on, the agent is rewritten so it
/// follows the app if it was moved since it was enabled.
pub fn set(enabled: bool) -> Result<(), String> {
    let path = plist_path().ok_or("HOME is not set")?;
    if !enabled {
        return match fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>{LABEL}</string>
  <key>ProgramArguments</key>
  <array>
    <string>{}</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
  <key>LimitLoadToSessionType</key>
  <string>Aqua</string>
  <key>ProcessType</key>
  <string>Interactive</string>
</dict>
</plist>
"#,
        escape(&exe.to_string_lossy())
    );
    if fs::read_to_string(&path).is_ok_and(|old| old == plist) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(&path, plist).map_err(|e| e.to_string())
}
