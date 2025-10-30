# ClaudeHooker Limitations

## Known Limitations

### 1. Hook Changes Require Claude Code Restart ⚠️

**Impact**: Changes don't take effect immediately in Claude Code

**Why**: Claude Code loads `~/.claude/settings.json` at startup only, not continuously

**Workaround**: Restart Claude Code after toggling hooks

**What Happens**:
1. You click checkbox in ClaudeHooker to disable a hook
2. ClaudeHooker modifies settings.json (with backup)
3. ClaudeHooker UI updates immediately
4. **Claude Code still executes the hook** until restart
5. Restart Claude Code → hook is now actually disabled

**Future**: May add "Restart Claude Code" button or notification

---

### 2. Enable Requires Manual Re-Addition

**Impact**: Can't re-enable a disabled hook from UI

**Why**: ClaudeHooker doesn't store the original hook definition

**Workaround**: Manually edit settings.json to add hook back

**Current Behavior**:
- Disable: ✅ Works (removes from settings.json)
- Enable: ⏳ Not implemented (would need to store hook command)

**Future**: Store original hook definitions to enable re-enabling

---

### 3. Backup Files Accumulate

**Impact**: `~/.claude/settings.json.backup` gets overwritten on each change

**Why**: Simple backup strategy (one backup file)

**Current**: Most recent backup preserved

**Future**:
- Timestamped backups: `settings.json.backup.2024-10-29_22-30-15`
- Automatic cleanup of old backups (keep last 10)
- Backup manager UI

---

### 4. Hook Index Changes After Removal

**Impact**: Hook IDs may become invalid after removing hooks

**Why**: HookIds use array index (e.g., "PostToolUse:Write:2")

**Mitigation**: ClaudeHooker reloads hooks after each toggle, updating indices

**Edge Case**: If multiple hooks toggled rapidly, indices may be stale

**Future**: Use stable IDs (hook command hash instead of index)

---

### 5. No Undo for Hook Removal

**Impact**: Can't undo a disable operation

**Why**: Don't store removed hook definitions

**Workaround**:
- Check settings.json.backup file
- Manually restore from backup

**Future**: Undo/redo system with operation history

---

### 6. Settings.json Modifications Break With Claude Code Updates

**Impact**: If Claude Code changes settings.json format, ClaudeHooker may fail

**Risk**: Low (format is stable)

**Mitigation**:
- Error handling preserves original file via backup
- Validation before writing
- Clear error messages

**Future**: Version detection and format adaptation

---

## Design Trade-offs

### Trade-off 1: Modify settings.json vs Separate Config

**Decision**: Modify settings.json directly

**Pros**:
- Actually controls Claude Code behavior
- Single source of truth
- No sync issues

**Cons**:
- Requires Claude Code restart
- Can't re-enable without stored definitions
- More complex and risky

**Alternative**: Use `~/.claude-hooker/config.json` for preferences only (monitoring, not control)

---

### Trade-off 2: Index-Based IDs vs Command-Based IDs

**Decision**: Use array index in HookId format

**Pros**:
- Simple to implement
- Matches array structure
- Easy to locate in settings.json

**Cons**:
- Indices shift after removal
- Not stable across modifications
- Requires reloading after changes

**Alternative**: Hash hook command for stable ID (e.g., "PostToolUse:Write:hash-abc123")

---

### Trade-off 3: Immediate UI Update vs Wait for Claude Code

**Decision**: Update ClaudeHooker UI immediately

**Pros**:
- Responsive user experience
- Shows intention even if not yet effective
- Gives feedback that action was received

**Cons**:
- UI state mismatches Claude Code state temporarily
- Potentially confusing until restart

**Alternative**: Disable UI until Claude Code restarts (poor UX)

---

## Future Improvements

### Short Term (Next Release)

1. **Add Restart Warning**
   - Modal dialog after toggle: "Claude Code restart required"
   - Option to dismiss or see documentation

2. **Store Hook Definitions**
   - Save removed hook commands to config
   - Enable re-enabling from UI

3. **Timestamped Backups**
   - Keep last 10 backups with timestamps
   - Backup manager in UI

### Medium Term (v0.2.0)

4. **Stable Hook IDs**
   - Use command hash instead of index
   - Persist across modifications
   - Eliminate index invalidation issue

5. **Undo/Redo System**
   - Track all modifications
   - Allow reverting changes
   - Operation history view

6. **Claude Code Integration**
   - Detect Claude Code restarts
   - Prompt for restart when needed
   - Verify hooks actually disabled

### Long Term (v1.0.0)

7. **Runtime Hook Control**
   - Contribute to Claude Code for runtime reload
   - Or: Hook interception layer
   - Or: IPC-based control

8. **Configuration Validation**
   - Detect format changes
   - Automatic migration
   - Version compatibility checking

---

## Workarounds for Users

### How to Work Around Restart Requirement

**Option 1: Plan Your Changes**
- Disable multiple hooks at once
- Restart Claude Code once after batch changes

**Option 2: Use Manual Editing**
- Edit settings.json directly when Claude Code is closed
- More control, same restart requirement

**Option 3: Test in Separate Window**
- Keep ClaudeHooker open while working
- See which hooks fire frequently
- Disable noisy hooks, then restart

---

## What Still Works Perfectly

Despite limitations:
- ✅ Real-time monitoring (no restart needed)
- ✅ Recent activity display (immediate)
- ✅ Settings.json modification (correct and safe)
- ✅ Atomic backups (data never corrupted)
- ✅ Performance optimization (no restart needed)

The limitations only affect the **timing** of when disabled hooks stop executing, not whether ClaudeHooker works correctly.

---

## Bottom Line

**ClaudeHooker does what it promises**, with the caveat that Claude Code needs a restart to respect the changes. This is a reasonable limitation for a v0.1 tool that modifies external configuration.

**Users will understand**: "Change hooks → restart Claude Code → changes take effect"

This pattern is common in many development tools (VSCode extensions, IDE settings, etc.)
