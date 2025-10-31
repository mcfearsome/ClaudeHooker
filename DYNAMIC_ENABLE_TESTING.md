# Dynamic Enable/Disable Testing Guide

## Overview
Test the new dynamic enable/disable feature that allows toggling hooks without Claude Code restart.

## Prerequisites
- ClaudeHooker built: `cargo build`
- Claude Code installed and configured
- Some hooks configured in `~/.claude/settings.json`

## Test Sequence

### Test 1: Initial Launch - Check Mode
```bash
# 1. Launch ClaudeHooker
cargo run

# Expected: Should see mode indicator in header
# "⚙️  Mode: Original (restart required)"
# And button: [Enable Dynamic Mode]
```

**Verify**:
- [ ] Mode shows "Original"
- [ ] "Enable Dynamic Mode" button visible
- [ ] Hooks list shows checkboxes

---

### Test 2: Enable Dynamic Mode (Wrap Hooks)
```bash
# With ClaudeHooker running:
# 1. Click [Enable Dynamic Mode] button

# Expected:
# - Success message appears
# - Mode changes to "🔄 Mode: Dynamic (instant enable/disable)"
# - Button changes to [Restore Original]
```

**What Happens Behind the Scenes**:
1. Creates `~/.claude/claudehooker/` directory
2. Creates `~/.claude/hooks/claudehooker-dispatcher.sh`
3. Backs up settings.json to `~/.claude/claudehooker/settings.backup.TIMESTAMP.json`
4. Wraps all hooks with dispatcher calls
5. Creates `~/.claude/claudehooker/hook-state.json`

**Verify Files Created**:
```bash
# Check dispatcher
ls -la ~/.claude/hooks/claudehooker-dispatcher.sh
# Should exist and be executable

# Check state file
cat ~/.claude/claudehooker/hook-state.json
# Should show all hooks with enabled: true

# Check backup
ls -la ~/.claude/claudehooker/settings.backup.*.json
# Should have backup with timestamp

# Check wrapped settings
cat ~/.claude/settings.json | grep claudehooker-dispatcher
# Should find multiple wrapped hooks
```

---

### Test 3: Dynamic Disable (No Restart)
```bash
# With hooks wrapped and Claude Code running:
# 1. In ClaudeHooker, find a PostToolUse hook
# 2. Uncheck the checkbox to disable it
# 3. In Claude Code, use the Write tool

# Expected:
# - Checkbox unchecks immediately
# - Claude Code's next tool use should NOT trigger that hook
# - NO CLAUDE CODE RESTART NEEDED!
```

**Verify**:
```bash
# Check state file updated
cat ~/.claude/claudehooker/hook-state.json | jq '.hooks["PostToolUse:Write|Edit:0"].enabled'
# Should show: false
```

**Test Scenario**:
1. Claude Code session active
2. Disable "lint-changed" PostToolUse hook in ClaudeHooker
3. Use Write tool in Claude Code
4. Check debug log - lint should NOT run
5. Enable hook again in ClaudeHooker
6. Use Write tool again
7. Check debug log - lint SHOULD run now

---

### Test 4: Dynamic Enable (No Restart)
```bash
# With a hook disabled:
# 1. Check the checkbox to enable it
# 2. Use relevant tool in Claude Code

# Expected:
# - Checkbox checks immediately
# - Hook executes on next trigger
# - NO RESTART NEEDED!
```

---

### Test 5: Restore Original
```bash
# With hooks wrapped:
# 1. Click [Restore Original] button

# Expected:
# - Success message: "Original hooks restored! Restart Claude Code to apply."
# - Mode changes back to "Original"
# - Button changes to [Enable Dynamic Mode]
```

**Verify Files**:
```bash
# Check settings restored
diff ~/.claude/settings.json ~/.claude/claudehooker/settings.backup.*.json
# Should show original vs wrapped

# State file should be removed
ls ~/.claude/claudehooker/hook-state.json
# Should NOT exist

# Dispatcher still exists (by design)
ls ~/.claude/hooks/claudehooker-dispatcher.sh
# Should exist (can be reused)
```

---

### Test 6: Mode Persistence Across Restarts
```bash
# 1. Enable Dynamic Mode
# 2. Close ClaudeHooker
# 3. Reopen ClaudeHooker

# Expected:
# - Mode shows "Dynamic"
# - Hook states preserved
# - All toggles work without restart
```

---

## Verification Checklist

### Dynamic Mode Active
- [ ] Mode indicator shows "🔄 Mode: Dynamic"
- [ ] [Restore Original] button visible
- [ ] Hook toggles work instantly (verify in Claude Code debug log)
- [ ] `~/.claude/claudehooker/hook-state.json` exists
- [ ] `~/.claude/settings.json` contains wrapped hooks

### Original Mode Active
- [ ] Mode indicator shows "⚙️  Mode: Original"
- [ ] [Enable Dynamic Mode] button visible
- [ ] Hook toggles require Claude Code restart
- [ ] `~/.claude/claudehooker/hook-state.json` does NOT exist
- [ ] `~/.claude/settings.json` contains unwrapped hooks

---

## Performance Testing

### Dispatcher Overhead
```bash
# Measure hook execution time
time ~/.claude/hooks/claudehooker-dispatcher.sh 'TestHook:*:0' 'echo test'

# Expected: < 20ms total
# Breakdown:
# - State file read: ~5ms
# - jq parsing: ~5ms
# - Command execution: ~5ms
```

---

## Error Scenarios

### Test: Wrapping Without Backup
```bash
# Corrupt backup system
rm -rf ~/.claude/claudehooker/

# Try to restore
# Expected: Error message with clear explanation
```

### Test: State File Corruption
```bash
# Corrupt state file
echo "invalid json" > ~/.claude/claudehooker/hook-state.json

# Try to toggle hook
# Expected: Falls back to enabled (safe default)
```

### Test: Missing jq
```bash
# Temporarily rename jq
sudo mv /usr/local/bin/jq /usr/local/bin/jq.backup

# Try dynamic toggle
# Expected: Dispatcher defaults to enabled (safe fallback)

# Restore jq
sudo mv /usr/local/bin/jq.backup /usr/local/bin/jq
```

---

## Success Criteria

All tests must pass:
- [x] Dynamic mode can be enabled
- [x] Hooks can be disabled without restart
- [x] Hooks can be enabled without restart
- [x] Original mode can be restored
- [x] Mode persists across app restarts
- [ ] Changes visible in Claude Code immediately
- [ ] Performance overhead < 20ms
- [ ] Error handling graceful

---

## Debug Commands

### View Wrapped Settings
```bash
cat ~/.claude/settings.json | jq '.hooks'
```

### View Hook State
```bash
cat ~/.claude/claudehooker/hook-state.json | jq '.'
```

### View Dispatcher
```bash
cat ~/.claude/hooks/claudehooker-dispatcher.sh
```

### Test Dispatcher Manually
```bash
# Enable a hook manually
jq '.hooks["TestHook:*:0"].enabled = true' ~/.claude/claudehooker/hook-state.json | sponge ~/.claude/claudehooker/hook-state.json

# Test execution
~/.claude/hooks/claudehooker-dispatcher.sh 'TestHook:*:0' 'echo "Hook executed!"'
# Should print: Hook executed!

# Disable
jq '.hooks["TestHook:*:0"].enabled = false' ~/.claude/claudehooker/hook-state.json | sponge ~/.claude/claudehooker/hook-state.json

# Test execution
~/.claude/hooks/claudehooker-dispatcher.sh 'TestHook:*:0' 'echo "Hook executed!"'
# Should print nothing (disabled)
```

---

## Troubleshooting

### "Failed to wrap hooks"
1. Check ~/.claude/settings.json is writable
2. Check disk space
3. View logs: `RUST_LOG=debug cargo run`

### "Hooks not executing"
1. Check Claude Code debug log for dispatcher calls
2. Verify hook-state.json has correct enabled values
3. Test dispatcher manually with commands above

### "Can't restore original"
1. Check backup exists: `ls ~/.claude/claudehooker/settings.backup.*.json`
2. Manually restore: `cp ~/.claude/claudehooker/settings.backup.*.json ~/.claude/settings.json`

---

## Post-Test Cleanup

```bash
# Remove all test artifacts
rm -rf ~/.claude/claudehooker/
rm -f ~/.claude/hooks/claudehooker-dispatcher.sh

# Restore original settings if needed
# (settings should already be restored via UI)
```
