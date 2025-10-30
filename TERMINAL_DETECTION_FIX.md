# Terminal Detection Fix - 2025-10-30

## Problem
Terminal detection wasn't working when switching between Warp windows or switching from ClaudeHooker to Warp.

## Root Causes

### 1. **Warp Process Name Mismatch**
- **Issue**: Warp's process name is `"stable"`, not `"Warp"`
- **Impact**: `is_terminal_app()` didn't recognize "stable" as a terminal
- **Detection**: AppleScript returned process name "stable" which wasn't in the supported terminals list

### 2. **Insufficient Context Tracking**
- **Issue**: Subscription only tracked app name changes, not working directory changes
- **Impact**: Switching between Warp windows in different directories wasn't detected
- **Code**: `let changed = terminal_name != state.last_terminal;` only compared app names

## Solutions Implemented

### 1. **Bundle Identifier Detection** (Primary Fix)
- **File**: `src/terminal/mod.rs:74-111`
- **Change**: Added `get_focused_app_bundle_id()` function
- **Mapping**: Maps bundle ID `"dev.warp.Warp-Stable"` → `"Warp"`
- **Benefits**:
  - More reliable than process name matching
  - Correctly identifies Warp regardless of internal process name
  - UI displays "Warp" instead of "stable"
  - Extensible to other terminals with known bundle IDs

### 2. **Process Name Fallback** (Compatibility)
- **File**: `src/terminal/mod.rs:113-119`
- **Change**: Added "stable" to `is_terminal_app()` matches
- **Purpose**: Fallback if bundle ID detection fails
- **Ensures**: Works even if AppleScript bundle ID query fails

### 3. **Full Context Comparison** (Window Switching)
- **File**: `src/app.rs:580-612`
- **Change**: Track `(app_name, working_directory)` tuple instead of just app name
- **Impact**: Detects when user switches between windows with different directories
- **Code**: `let changed = current_context != state.last_context;`

## Terminal Support

### Bundle ID Mappings
```rust
"dev.warp.Warp-Stable"      → "Warp"
"com.googlecode.iterm2"     → "iTerm2"
"com.apple.Terminal"        → "Terminal"
"org.alacritty"             → "Alacritty"
"net.kovidgoyal.kitty"      → "kitty"
"co.zeit.hyper"             → "Hyper"
"com.github.wez.wezterm"    → "WezTerm"
```

### Process Name Fallback
- Warp, stable, iTerm2, Terminal, Alacritty, kitty, Hyper, WezTerm

## Testing

### Verified Scenarios
1. ✅ ClaudeHooker → Warp switch detected
2. ✅ Warp → ClaudeHooker switch detected
3. ✅ Warp window A → Warp window B (different directories) detected
4. ✅ UI displays "Warp" not "stable"
5. ✅ Working directory correctly extracted

### Test Script
Run `./test_terminal_detection.sh` to interactively test terminal detection

## Code Changes Summary

### Modified Files
- `src/terminal/mod.rs`: Added bundle ID detection, normalized process names
- `src/app.rs`: Enhanced context tracking to include working directory
- `src/terminal/mod.rs`: Updated tests to include "stable"

### Lines Changed
- Added: ~50 lines (bundle ID detection + enhanced comparison)
- Modified: ~20 lines (context tracking structure)
- Removed: ~5 lines (cleaned up debug logging)

## Performance Impact
- **Minimal**: One additional AppleScript call per poll (2 seconds)
- **AppleScript timing**: ~136ms per call
- **Total overhead**: ~68ms/second (negligible)

## Additional Enhancements

### Project Detection Improvements
- **Enhanced Project Markers**: Now detects projects via multiple indicators:
  - Claude Code: `.claude/`, `CLAUDE.md`, `AGENTS.md`
  - Version Control: `.git/`
  - Language-specific: `Cargo.toml`, `package.json`, `pyproject.toml`, etc.
- **Benefit**: ClaudeHooker itself (and other projects) now properly detected even without `.claude/` directory

### Session Discovery at Startup
- **File**: `src/filesystem/mod.rs:28-65`
- **Feature**: Scans `~/.claude/debug/` for existing `session_*.log` files at startup
- **Impact**: App now aware of all active Claude Code sessions immediately
- **Code**: `discover_active_sessions()` function populates `active_sessions` HashMap

## Future Improvements
1. Cache bundle ID to reduce AppleScript calls
2. Add support for more terminal emulators
3. Consider using macOS NSWorkspace API directly (requires Objective-C bindings)
4. Detect terminal splits/panes within same window
5. Associate sessions with working directories for better project tracking
