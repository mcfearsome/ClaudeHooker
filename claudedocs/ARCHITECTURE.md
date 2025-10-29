# ClaudeHooker Architecture

## Overview

ClaudeHooker is a macOS GUI application written in Rust using the Iced framework that monitors and manages Claude Code hook execution in real-time.

## System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        ClaudeHooker GUI                         │
│                       (Iced Framework)                          │
└────────────────────┬────────────────────────────────────────────┘
                     │
        ┌────────────┴───────────────┐
        │                            │
        ▼                            ▼
┌──────────────────┐      ┌──────────────────────┐
│  FS Monitoring   │      │  Terminal Detection  │
│  (FSEvents API)  │      │ (Accessibility API)  │
└────────┬─────────┘      └──────────┬───────────┘
         │                           │
         │                           │
         ▼                           ▼
┌──────────────────┐      ┌──────────────────────┐
│  ~/.claude/      │      │  Active Terminal     │
│  - debug/        │      │  - Warp              │
│  - logs/         │      │  - iTerm2            │
│  - settings.json │      │  - Terminal.app      │
│  - projects/     │      │  - Alacritty/Kitty   │
└──────────────────┘      └──────────────────────┘
```

## Core Components

### 1. Filesystem Monitoring Layer
**Purpose**: Event-driven detection of Claude Code activity

**Mechanism**: macOS FSEvents API (not polling)
- Kernel-level filesystem notifications
- ~1ms latency from change to event
- Low CPU usage, efficient batching

**Watched Locations**:
- `~/.claude/debug/*.txt` - Session debug logs
- `~/.claude/logs/*.log` - General application logs
- `~/.claude/settings.json` - Hook configuration
- `~/.claude/projects/*/` - Project-specific sessions
- Discovered project `.claude/` directories

**Events Handled**:
- New debug log file → New Claude Code session started
- Settings.json modified → Hook configuration changed
- Project directory changes → Multi-project support

### 2. Terminal Detection Layer
**Purpose**: Identify active Claude Code session and project context

**Primary Mechanism**: macOS Accessibility API + NSWorkspace
- Detect focused terminal application
- Extract window/tab information
- Determine working directory

**Supported Terminals**:
- **Warp**: CLI queries or environment variables
- **iTerm2**: AppleScript queries
- **Terminal.app**: Window title + process inspection
- **Alacritty/Kitty**: Process tree walking

**Context Extracted**:
- Terminal application name
- Window title
- Current working directory
- Active Claude Code session ID (if any)

### 3. Hook Management Layer
**Purpose**: Parse, track, and control hook execution

**Hook Registry**:
```rust
struct HookRegistry {
    session_start: Vec<Hook>,
    user_prompt_submit: Vec<Hook>,
    pre_tool_use: Vec<Hook>,
    post_tool_use: Vec<Hook>,
    stop: Vec<Hook>,
    subagent_stop: Vec<Hook>,
}

struct Hook {
    id: HookId,
    hook_type: HookType,
    matcher: String,  // e.g., "Write|Edit|MultiEdit"
    command: String,  // e.g., "claudekit-hooks run lint-changed"
    enabled: bool,
    metadata: HookMetadata,
}
```

**Operations**:
- Parse `settings.json` for hook configuration
- Track hook execution from debug logs
- Enable/disable hooks via atomic settings updates
- Maintain execution history and performance metrics

### 4. State Management
**Purpose**: Centralized application state using Iced's Elm architecture

```rust
struct AppState {
    // Core data
    hook_registry: HookRegistry,
    active_sessions: HashMap<SessionId, Session>,
    active_terminal: Option<TerminalContext>,
    discovered_projects: Vec<ClaudeProject>,

    // Execution tracking
    execution_history: Vec<HookExecution>,
    performance_metrics: PerformanceMetrics,

    // UI state
    selected_hook: Option<HookId>,
    filter_state: FilterState,
    view_mode: ViewMode,
}
```

### 5. UI Layer (Iced Framework)
**Purpose**: Declarative, efficient UI with Elm architecture

**Message Flow**:
```rust
enum Message {
    // Filesystem events
    FileSystemEvent(FSEvent),
    NewDebugLog(PathBuf),
    SettingsChanged,

    // Terminal detection
    TerminalActivated(TerminalContext),
    WorkingDirectoryChanged(PathBuf),

    // User interactions
    ToggleHook(HookId),
    FilterChanged(Filter),
    SelectHook(HookId),

    // Updates
    Tick,
}
```

**Update Cycle**:
1. Event/user action produces `Message`
2. `update()` function processes message, updates state
3. `view()` function renders UI from state
4. Subscriptions provide external events

## Event Flow Diagrams

### Hook Execution Flow
```
Claude Code
    │
    ├─ Triggers hook (e.g., PostToolUse:Write)
    │
    ├─ Writes to debug log: ~/.claude/debug/{session}.txt
    │
    ▼
FSEvents API
    │
    ├─ Detects file modification
    │
    ▼
ClaudeHooker
    │
    ├─ Parses new log entry
    │
    ├─ Identifies hook execution:
    │   - Hook name
    │   - Trigger
    │   - Timestamp
    │   - Status (running/success/failed)
    │
    ├─ Updates execution history
    │
    ▼
UI Update
    │
    ├─ Shows real-time execution indicator
    ├─ Updates performance metrics
    └─ Logs execution details
```

### Terminal Focus Flow
```
User switches terminal window/tab
    │
    ▼
NSWorkspace Notification
    │
    ├─ Application activated event
    │
    ▼
Accessibility API
    │
    ├─ Query focused application
    ├─ Extract window title
    │
    ▼
App-Specific Detection
    │
    ├─ Warp → CLI query for pwd
    ├─ iTerm2 → AppleScript query
    ├─ Terminal → Process inspection
    │
    ▼
Project Discovery
    │
    ├─ Check if pwd contains .claude/
    ├─ Load project-specific hooks
    │
    ▼
UI Update
    │
    ├─ Switch to project view
    └─ Display active session hooks
```

## Data Flow

### On Application Launch
```
1. Initialize FSEvents watcher
2. Register NSWorkspace notifications
3. Load global hooks from ~/.claude/settings.json
4. Discover all Claude Code projects
5. Check for active sessions
6. Detect currently focused terminal
7. Render initial UI state
```

### During Active Monitoring
```
Loop:
    1. Await event (FSEvents, Focus Change, User Input)
    2. Process event:
        - FSEvent → Parse log, update execution state
        - Focus Change → Switch project context
        - User Input → Modify settings, update filters
    3. Update application state
    4. Trigger UI re-render
    5. Continue loop
```

### Hook Toggle Operation
```
1. User clicks toggle on hook
2. UI sends ToggleHook(hook_id) message
3. update() function:
    a. Read current settings.json
    b. Modify hook.enabled field
    c. Validate JSON structure
    d. Create backup of settings.json
    e. Atomically write new settings.json
4. UI reflects new enabled state
5. FSEvents detects settings change
6. Reload hook registry
```

## Security & Safety

### Permissions Required
- **Accessibility**: Detect focused terminal application (user grants once)
- **Full Disk Access**: Read ~/.claude directory (may be needed depending on security settings)

### Permissions NOT Required
- **Screen Recording**: Not needed with Accessibility API approach
- **Input Monitoring**: Read-only operation, no input capture

### Safety Mechanisms
- **Atomic Settings Updates**: Never corrupt settings.json
- **Settings Backup**: Automatic backup before modifications
- **JSON Validation**: Verify structure before writing
- **Read-Only Monitoring**: No modification of debug logs or Claude Code state
- **Audit Logging**: Track all settings changes and hook toggles

## Performance Characteristics

### FSEvents Monitoring
- **CPU Usage**: < 0.1% idle, < 1% during active sessions
- **Memory**: ~50MB base, +10MB per active session
- **Latency**: < 5ms from filesystem change to UI update

### Terminal Detection
- **Focus Switch Latency**: < 10ms
- **Working Directory Extraction**: < 50ms (app-dependent)
- **CPU Impact**: Negligible (event-driven)

### UI Rendering
- **Frame Rate**: 60fps for animations, 1fps for static views
- **Update Latency**: < 16ms for user interactions
- **Memory**: Iced's retained mode, efficient reuse

## Scalability Considerations

### Multiple Sessions
- Support 10+ concurrent Claude Code sessions
- Per-session resource isolation
- Efficient log parsing (stream processing, not full reads)

### Large Projects
- Handle 100+ projects in discovery
- Lazy loading of project hooks
- Indexed search for execution history

### Long-Running Sessions
- Log rotation awareness
- Memory-bounded execution history (configurable limit)
- Efficient historical data queries

## Future Architecture Enhancements

### Phase 2: Bidirectional Communication
```
┌──────────────┐              ┌──────────────┐
│ ClaudeHooker │◄─────────────►│  Claude Code │
└──────────────┘   Unix Socket └──────────────┘
       │                              │
       ├─ Subscribe to hook events    │
       ├─ Real-time execution stream  │
       ├─ Request hook enable/disable │
       └─ Query session state         │
```

Benefits:
- No log parsing required
- Sub-millisecond latency
- Hook interception (approve/block/modify)
- Richer event data

### Phase 3: Multi-Machine Support
- Network-based monitoring of remote Claude Code instances
- Centralized hook management
- Team hook sharing

### Phase 4: Hook Marketplace
- Community hook repository
- One-click installation
- Rating and reviews
- Automatic updates
