# Dynamic Enable/Disable Design

## Problem
Currently, enabling/disabling hooks requires Claude Code restart because:
- Hooks are loaded from settings.json at startup
- No mechanism to reload hooks during runtime
- Settings changes don't take effect until restart

## Solution: ClaudeHooker Dispatcher Architecture

### Core Concept
Replace all user hooks with ClaudeHooker dispatchers that:
1. Check if the original hook is enabled (via state file)
2. Execute the original hook if enabled
3. Skip execution if disabled

**Result**: Enable/disable state changes take effect immediately!

## Architecture

### Current Flow (Requires Restart)
```
Claude Code → Reads settings.json → Loads hooks → Executes directly
                                                    ↓
                                                  user's command
```

### New Flow (Dynamic)
```
Claude Code → Reads settings.json → Loads ClaudeHooker dispatchers
                                            ↓
                                    claudehooker-dispatcher.sh
                                            ↓
                                    Reads ~/.claude/claudehooker/hook-state.json
                                            ↓
                                    If enabled: Execute original hook
                                    If disabled: Skip (exit 0)
```

## Implementation Plan

### 1. Hook State File
**Location**: `~/.claude/claudehooker/hook-state.json`

**Format**:
```json
{
  "hooks": {
    "PreToolUse:Read|Edit|Write:0": {
      "enabled": true,
      "original_command": "claudekit-hooks run file-guard"
    },
    "PostToolUse:Write|Edit:0": {
      "enabled": false,
      "original_command": "claudekit-hooks run lint-changed"
    }
  },
  "backup": {
    "original_settings": "<path-to-backup>"
  }
}
```

### 2. ClaudeHooker Dispatcher Script
**Location**: `~/.claude/hooks/claudehooker-dispatcher.sh`

**Purpose**: Universal hook dispatcher that checks enable state

**Logic**:
```bash
#!/bin/bash
# ClaudeHooker Universal Hook Dispatcher

HOOK_ID="$1"        # e.g., "PreToolUse:Read|Edit:0"
ORIGINAL_CMD="$2"   # e.g., "claudekit-hooks run file-guard"
shift 2             # Remove first two args, pass rest to original command

STATE_FILE="$HOME/.claude/claudehooker/hook-state.json"

# Check if hook is enabled
if jq -e ".hooks[\"$HOOK_ID\"].enabled == true" "$STATE_FILE" > /dev/null 2>&1; then
    # Hook is enabled, execute original command
    eval "$ORIGINAL_CMD"
else
    # Hook is disabled, exit silently
    exit 0
fi
```

### 3. Hook Wrapping Process

**Step 1: Backup Original Settings**
- Copy settings.json to `~/.claude/claudehooker/settings.backup.json`
- Store backup path in hook-state.json

**Step 2: Wrap Each Hook**
Original:
```json
{
  "type": "command",
  "command": "claudekit-hooks run file-guard"
}
```

Wrapped:
```json
{
  "type": "command",
  "command": "~/.claude/hooks/claudehooker-dispatcher.sh 'PreToolUse:Read|Edit:0' 'claudekit-hooks run file-guard'"
}
```

**Step 3: Update settings.json**
- Replace all hook commands with dispatcher calls
- Write atomically with temp file

**Step 4: Initialize hook-state.json**
- Create entry for each hook
- Set all hooks to enabled by default
- Store original commands

### 4. Enable/Disable Operations

**Enable Hook**:
1. Update hook-state.json: `"enabled": true`
2. No Claude Code restart needed!
3. Next hook execution will run

**Disable Hook**:
1. Update hook-state.json: `"enabled": false`
2. No Claude Code restart needed!
3. Hook is skipped on next execution

**Restore Original**:
1. Copy settings.backup.json → settings.json
2. Delete hook-state.json
3. Restart Claude Code to pick up original hooks

## UI Changes

### New "Hook Management" Section
```
┌─────────────────────────────────────────────────┐
│ Hook Management Mode: [Wrapped] [Original]     │
│                                                  │
│ ⚠️  Wrapped Mode: Hooks controlled by           │
│     ClaudeHooker (no restart needed)            │
│                                                  │
│ [Wrap All Hooks] [Restore Original]             │
└─────────────────────────────────────────────────┘
```

### Hook List Changes
When wrapped:
```
✅ [Enabled]  PreToolUse: file-guard    [🔄 Wrapped]
⬜ [Disabled] PostToolUse: lint-changed [🔄 Wrapped]
```

## Implementation Phases

### Phase 1: Core Infrastructure
- [ ] Create hook-state.json format
- [ ] Write claudehooker-dispatcher.sh script
- [ ] Add backup/restore functions

### Phase 2: Hook Wrapping
- [ ] Parse existing hooks from settings.json
- [ ] Generate wrapped versions
- [ ] Atomic settings.json replacement
- [ ] Initialize hook-state.json

### Phase 3: State Management
- [ ] Update hook-state.json on enable/disable
- [ ] Atomic state file updates
- [ ] Validation and error handling

### Phase 4: UI Integration
- [ ] Show wrap/restore buttons
- [ ] Indicate wrapped hooks in UI
- [ ] Real-time enable/disable (no restart)
- [ ] Restore original functionality

## Benefits

**For Users**:
- ✅ Instant enable/disable (no restart)
- ✅ Experiment with hook configurations
- ✅ Quickly disable problematic hooks
- ✅ Always can restore original

**For Developers**:
- ✅ Non-invasive (preserves original settings)
- ✅ Reversible (one-click restore)
- ✅ Transparent (user can see wrapped hooks)

## Risks & Mitigation

### Risk: Settings Corruption
**Mitigation**: Atomic writes, automatic backups, validation

### Risk: Performance Overhead
**Mitigation**: Dispatcher is lightweight (~10ms overhead), state file is small

### Risk: Hook Complexity
**Mitigation**: Clear UI showing wrapped vs original mode

### Risk: Compatibility
**Mitigation**: Original mode always available, can restore anytime

## Testing Strategy

1. **Wrap Test**: Wrap hooks, verify settings.json updated
2. **Enable Test**: Toggle hook on, verify it executes
3. **Disable Test**: Toggle hook off, verify it's skipped
4. **Restore Test**: Restore original, verify settings.json reverted
5. **Persistence Test**: Changes survive app restart
6. **Performance Test**: Measure dispatcher overhead

## Success Criteria

- [ ] Enable/disable works without Claude Code restart
- [ ] State changes visible immediately in ClaudeHooker UI
- [ ] Hook execution respects enabled/disabled state
- [ ] Original settings can be restored perfectly
- [ ] No data loss or corruption
- [ ] Performance overhead < 20ms per hook
