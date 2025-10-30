# Integrated Installer Feature

## Overview

ClaudeHooker now includes a built-in installer for project-local hooks infrastructure! The app automatically detects if the dispatcher is missing and offers one-click installation.

## User Experience Flow

### 1. First Launch Detection
When you launch ClaudeHooker for the first time (or if dispatcher isn't installed):

```
┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
┃ 💡 Project-Local Hooks Available!                ┃
┃ Install dispatcher to enable per-project hooks   ┃
┃ [Install]  [Dismiss]                             ┃
┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛
```

### 2. One-Click Installation
Click **[Install]** button:
- Creates `~/.claude/hooks/` directory
- Installs `project-hook-dispatcher.sh` script
- Updates `~/.claude/settings.json` safely
- Creates automatic backup
- Shows success message

### 3. Post-Installation
- Banner disappears
- App shows "✅ Dispatcher installed successfully!"
- Reminder: "Restart Claude Code to activate"

### 4. Dismiss Option
Click **[Dismiss]**:
- Hides banner for this session
- Banner reappears on next launch if still not installed
- Can always use shell scripts: `./install-project-hooks.sh`

## Technical Implementation

### Detection Logic (`src/app.rs:767-788`)
```rust
fn is_dispatcher_installed() -> bool {
    // 1. Check if dispatcher script exists
    let dispatcher_path = home.join(".claude/hooks/project-hook-dispatcher.sh");
    if !dispatcher_path.exists() { return false; }

    // 2. Check if settings.json references it
    let settings = fs::read_to_string(settings_path)?;
    settings.contains("project-hook-dispatcher.sh")
}
```

### Installation Logic (`src/app.rs:790-897`)
1. **Create Directory**: `~/.claude/hooks/`
2. **Write Script**: Dispatcher with proper shebang and logic
3. **Set Permissions**: `chmod +x` (Unix only)
4. **Update Settings**: Add SessionStart hook safely
5. **Backup**: Create `.json.backup` before modifying
6. **Validate**: Parse JSON to ensure no corruption

### UI Integration (`src/app.rs:333-352`)
- Banner shown at top of main view
- Non-intrusive dismissible prompt
- Clear action buttons
- Success/error feedback

## Benefits

### For Users
- **Zero Setup Friction**: One click vs manual script execution
- **Safe Installation**: Automatic backups and validation
- **Clear Feedback**: Know exactly what happened
- **Persistent Detection**: App remembers installation state

### For Developers
- **Testability**: Installation logic is Rust, can be unit tested
- **Reliability**: No dependency on external shell script availability
- **Cross-Platform**: Can adapt for Linux/Windows in future
- **Integrated UX**: Installation is part of natural workflow

## Installation Process Details

### What Gets Created

**1. Dispatcher Script** (`~/.claude/hooks/project-hook-dispatcher.sh`):
```bash
#!/bin/bash
HOOK_TYPE="${1:-session-start}"
PROJECT_HOOKS_DIR="$PWD/.claude/hooks"

if [[ -d "$PROJECT_HOOKS_DIR" ]]; then
    HOOK_FILE="$PROJECT_HOOKS_DIR/${HOOK_TYPE}.sh"
    if [[ -f "$HOOK_FILE" && -x "$HOOK_FILE" ]]; then
        echo "🔹 Running project-local hook: $HOOK_FILE"
        "$HOOK_FILE"
    fi
fi
```

**2. Settings.json Entry**:
```json
{
  "hooks": {
    "SessionStart": [
      {
        "matcher": "*",
        "hooks": [{
          "type": "command",
          "command": "~/.claude/hooks/project-hook-dispatcher.sh session-start"
        }]
      }
    ]
  }
}
```

**3. Backup File**: `~/.claude/settings.json.backup`

### Safety Features

- **Idempotent**: Safe to run multiple times (checks if already installed)
- **Atomic**: Settings updates are all-or-nothing
- **Reversible**: Backup created before any changes
- **Validated**: JSON parsing ensures no corruption
- **Non-Destructive**: Doesn't remove existing hooks

## Error Handling

### Possible Errors
| Error | Cause | Resolution |
|-------|-------|------------|
| "Could not determine home directory" | Rare system issue | Check system user profile |
| "Permission denied" | Disk permissions | Grant Full Disk Access to ClaudeHooker |
| "Invalid JSON" | Corrupted settings.json | Restore from backup |
| "Failed to create directory" | Filesystem issue | Check disk space and permissions |

### Recovery
All errors show in UI with clear messages. If installation fails:
1. Check error message in app
2. Verify `~/.claude/` directory exists
3. Try shell script: `./install-project-hooks.sh`
4. Report issue with error message

## Testing

### Manual Testing Sequence

**Test 1: First Launch (Dispatcher Not Installed)**
```bash
# Remove dispatcher if exists
rm -f ~/.claude/hooks/project-hook-dispatcher.sh

# Remove from settings.json
# (manually edit ~/.claude/settings.json to remove SessionStart dispatcher)

# Launch ClaudeHooker
cargo run

# Expected: Banner showing "💡 Project-Local Hooks Available!"
# Action: Click [Install]
# Expected: Success message, banner disappears
```

**Test 2: Already Installed**
```bash
# Dispatcher already exists

# Launch ClaudeHooker
cargo run

# Expected: No banner shown
# Expected: dispatcher_installed = true in app state
```

**Test 3: Installation Failure Recovery**
```bash
# Make ~/.claude read-only
chmod 444 ~/.claude/settings.json

# Launch ClaudeHooker, click [Install]
# Expected: Error message shown
# Expected: Banner still visible, can retry

# Restore permissions
chmod 644 ~/.claude/settings.json
```

### Future Unit Tests

```rust
#[test]
fn test_dispatcher_detection() {
    // Create temp directory structure
    // Test detection logic
}

#[test]
fn test_dispatcher_installation() {
    // Test installation to temp directory
    // Verify script created with correct permissions
    // Verify settings.json updated correctly
}

#[test]
fn test_idempotent_installation() {
    // Install twice
    // Verify no duplication
}
```

## Future Enhancements

1. **Auto-Reload**: Reload hooks after installation without manual restart
2. **Uninstall Button**: Remove dispatcher from within app
3. **Verification**: Test dispatcher actually works after installation
4. **Progress Indicator**: Show spinner during installation
5. **Tutorial**: Link to documentation about creating project hooks

## Shell Script Compatibility

The shell installer scripts (`install-project-hooks.sh`, `uninstall-project-hooks.sh`) remain available for:
- **CI/CD**: Automated setup in deployment scripts
- **Documentation**: Examples for manual installation
- **Fallback**: If GUI installation fails
- **Scripting**: Batch installation across multiple machines

Both approaches produce identical results - choose based on preference.
