# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

ClaudeHooker is a native macOS application that provides real-time monitoring and management of Claude Code hooks. Built in Rust using the Iced GUI framework with event-driven architecture leveraging macOS FSEvents and Accessibility APIs.

**Current Status**: Week 3 Complete - Real-time monitoring, enable/disable toggles, atomic settings updates

## Build Commands

```bash
# Development
cargo run                    # Run in dev mode
cargo check                  # Fast syntax check
cargo test                   # Run test suite

# Release
cargo build --release        # Optimized production build
cargo run --release          # Run release build

# Code Quality
cargo clippy                 # Linting
cargo fmt                    # Format code
```

## Architecture Overview

### Iced Framework (Elm Architecture)

The application uses Iced's functional reactive paradigm with three core components:

1. **State** (`ClaudeHookerApp` in `src/app.rs`): Immutable application state
2. **Messages** (`enum Message`): All possible events that can modify state
3. **Update** (`update()` function): Pure function transforming `(State, Message) → (State, Command)`
4. **View** (`view()` function): Pure function rendering `State → UI Elements`

**Key Pattern**: Every change flows through the Message → Update → View cycle. Never mutate state directly.

### Event-Driven Monitoring

**FSEvents API** (`src/filesystem/mod.rs`):
- Kernel-level filesystem notifications (~1ms latency, not polling)
- Watches `~/.claude/debug/`, `~/.claude/settings.json`
- Events: `NewDebugLog`, `DebugLogModified`, `SettingsChanged`

**Terminal Detection** (`src/terminal/mod.rs`):
- macOS Accessibility API + NSWorkspace for focused terminal detection
- Extracts working directory from active terminal (Warp, iTerm2, Terminal.app, etc.)
- Detects Claude Code projects via `.claude/` directory presence

**Subscriptions**: Iced subscriptions provide continuous event streams from FSEvents and terminal detection without blocking the UI.

### Hook Management System

**Hook Data Model** (`src/hooks/types.rs`):
```rust
struct Hook {
    id: HookId,           // Format: "HookType:Matcher:Index"
    hook_type: HookType,  // SessionStart, PreToolUse, PostToolUse, etc.
    matcher: String,      // Regex/glob: "Write|Edit|MultiEdit"
    command: String,      // Shell command to execute
    enabled: bool,        // Controlled by ClaudeHooker
    metadata: HookMetadata
}
```

**Hook ID Format**: `HookType:Matcher:Index`
- Example: `PostToolUse:Write|Edit|MultiEdit:0`
- Used for stable identification across settings reloads

**Settings Modification** (`src/hooks/settings_modifier.rs`):
- Atomic updates to `~/.claude/settings.json`
- Creates `.json.backup` before modifications
- Writes to `.json.tmp` then atomically renames
- Validates JSON structure before committing

### State Management Patterns

**Application State** (`src/app.rs:12-21`):
```rust
struct ClaudeHookerApp {
    hook_registry: HookRegistry,           // All configured hooks
    config: ClaudeHookerConfig,            // ClaudeHooker-specific config
    recent_events: VecDeque<HookEvent>,    // Last 100 hook executions
    active_sessions: HashMap<SessionId, PathBuf>,
    session_positions: HashMap<SessionId, u64>,  // For incremental log parsing
    active_terminal: Option<TerminalContext>
}
```

**Incremental Log Parsing** (`src/app.rs:309-400`):
- Tracks file position per session to avoid re-reading entire logs
- First read: Last 8KB (~100 lines) to avoid startup penalty
- Subsequent reads: From last position to end (only new content)
- Pattern: Hook trigger → Match count → Record execution event

### Message Flow

All state changes flow through `Message` enum variants:

- **`HooksLoaded(Result<HookRegistry, String>)`**: Initial hook loading from settings.json
- **`ConfigLoaded(Result<ClaudeHookerConfig, String>)`**: ClaudeHooker config loaded
- **`FileSystemEvent(FSEvent)`**: FSEvents notification (new log, settings change)
- **`ToggleHook(HookId)`**: User enables/disables hook via UI checkbox
- **`TerminalChanged(Option<TerminalContext>)`**: Terminal focus or working directory changed
- **`Tick`**: Periodic housekeeping

**Toggle Hook Flow** (`src/app.rs:131-172`):
1. Update ClaudeHooker config (in-memory)
2. Modify `~/.claude/settings.json` (atomic write)
3. Save ClaudeHooker config to disk
4. Reload hooks to reflect changes
5. Update UI state

## Module Structure

### `src/app.rs` (607 lines)
**Purpose**: Main Iced application, state management, event handling, UI rendering

**Key Responsibilities**:
- Iced application lifecycle (new, update, view, subscription)
- Hook execution tracking from debug logs
- UI rendering for hook registry, recent activity, terminal context
- Coordination between filesystem monitoring and terminal detection

**Important Functions**:
- `parse_and_track_hooks()`: Efficient incremental log parsing with position tracking
- `apply_config_to_registry()`: Sync ClaudeHooker config to hook registry enabled state
- `render_hook_type()`: Render hook sections with enable/disable checkboxes
- `filesystem_events()`, `terminal_detection()`: Iced subscription generators

### `src/hooks/`
**Purpose**: Hook data model, parsing, configuration, settings modification

**Modules**:
- `types.rs`: Core types (`Hook`, `HookRegistry`, `HookType`, `HookId`, `SessionId`)
- `parser.rs`: Parse `~/.claude/settings.json` into `HookRegistry`
- `config.rs`: ClaudeHooker-specific config (disabled hooks tracking)
- `settings_modifier.rs`: Atomic modification of Claude Code's settings.json

**Key Pattern**: HookRegistry is rebuilt from settings.json, then ClaudeHookerConfig overlay determines enabled/disabled state

### `src/filesystem/`
**Purpose**: FSEvents monitoring and debug log parsing

**Modules**:
- `mod.rs`: `FilesystemWatcher` using notify crate with FSEvents backend
- `log_parser.rs`: Parse Claude Code debug logs for hook execution events

**FSEvent Types**: `NewDebugLog`, `DebugLogModified`, `SettingsChanged`, `Other`

### `src/terminal/`
**Purpose**: Terminal detection via Accessibility API

**Capabilities**:
- Detect focused terminal application (NSWorkspace)
- Extract working directory (terminal-specific mechanisms)
- Check for Claude Code project (`.claude/` directory presence)

### `src/ui/`
**Purpose**: Reusable UI components (currently minimal, room for expansion)

## Critical Implementation Details

### Hook Enabled/Disabled State Management

**Two Sources of Truth**:
1. **Claude Code's settings.json**: Presence of hook in settings = enabled
2. **ClaudeHooker's config**: Tracks which hooks are disabled by ClaudeHooker

**Reconciliation** (`src/app.rs:402-407`):
```rust
fn apply_config_to_registry(&mut self) {
    for hook in self.hook_registry.all_hooks_mut() {
        hook.enabled = !self.config.is_hook_disabled(&hook.id);
    }
}
```

**Important**: Changes require Claude Code restart to take effect (limitation documented in LIMITATIONS.md)

### Atomic Settings Updates

**Pattern** (`src/hooks/settings_modifier.rs:38-76`):
1. Create `settings.json.backup`
2. Read and parse current settings
3. Apply modification (validate before write)
4. Write to `settings.json.tmp`
5. Atomically rename temp → settings.json

**Safety**: Never corrupts settings.json; backup always available

### Performance Optimization

**Efficient Log Parsing**:
- Session position tracking avoids re-reading entire logs
- First read: 8KB tail to minimize startup penalty
- FSEvents provides change notifications (~1ms latency)

**Memory Management**:
- Recent events limited to 100 entries (circular buffer with VecDeque)
- Log positions stored per session for incremental parsing

## Testing Patterns

Tests use standard Rust patterns:
- Unit tests in `#[cfg(test)] mod tests` within each module
- `tempfile` crate for filesystem tests
- `pretty_assertions` for clearer test output

**Run specific module tests**: `cargo test hooks::types`

## Common Development Workflows

### Adding a New Hook Type

1. Add variant to `HookType` enum in `src/hooks/types.rs`
2. Update `HookType::all()` and match arms in `as_str()`, `display_name()`
3. Add field to `HookRegistry` struct
4. Update `HookRegistry::get_hooks()` match arm
5. Update `all_hooks()` and `all_hooks_mut()` to include new field

### Extending UI

Iced uses declarative UI composition with widgets:
- `column![]`, `row![]`: Layout containers
- `text()`, `checkbox()`, `container()`: Basic widgets
- `scrollable()`: Scrollable container
- Return type: `Element<'_, Message>`

**Pattern**: Build UI tree bottom-up, compose with macros

### Adding New FSEvents

1. Add variant to `FSEvent` enum in `src/filesystem/mod.rs`
2. Update `FilesystemWatcher::process_event()` to detect and create event
3. Add handler in `app.rs` `Message::FileSystemEvent` match arm

## Dependencies

**UI**: `iced = { version = "0.12", features = ["tokio"] }`
**Async**: `tokio = { version = "1.35", features = ["full"] }`
**Filesystem**: `notify = { version = "6.1", features = ["macos_fsevent"] }`
**macOS APIs**: `accessibility-sys`, `cocoa`, `core-foundation`
**Serialization**: `serde`, `serde_json`
**Logging**: `tracing`, `tracing-subscriber`
**Error Handling**: `anyhow`, `thiserror`

## Known Limitations

See [LIMITATIONS.md](./LIMITATIONS.md) for current constraints:
- Hook changes require Claude Code restart
- Enable functionality not fully implemented (disable works)
- Terminal detection requires Accessibility permission

## Documentation

Comprehensive planning docs in `claudedocs/`:
- `ARCHITECTURE.md`: Detailed system design
- `MACOS_INTEGRATION.md`: Platform-specific implementation details
- `QUICKSTART.md`: Developer onboarding guide
- `IMPLEMENTATION_ROADMAP.md`: 9-week development timeline
