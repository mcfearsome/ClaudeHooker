# Technology Stack

## Core Framework

### Iced - GUI Framework
**Version**: 0.12+
**Why**: Elm architecture, Rust-native, mature ecosystem

**Pros**:
- Clean state management (Elm architecture)
- Declarative UI updates
- Good performance
- Cross-platform (future Linux/Windows support)
- Active development

**Cons**:
- Smaller ecosystem than web frameworks
- Learning curve for Elm architecture
- Less visual polish than native AppKit (acceptable tradeoff)

**Alternatives Considered**:
- **egui**: Immediate mode, simpler but less structured
- **gpui/purdah-ui**: Considered but Iced chosen for maturity
- **Tauri**: Web tech overhead, not pure Rust
- **Native AppKit**: Too much Objective-C boilerplate

## Dependencies

### Required Crates

```toml
[dependencies]
# UI Framework
iced = { version = "0.12", features = ["tokio", "image"] }

# Async Runtime
tokio = { version = "1.35", features = ["full"] }
futures = "0.3"

# Filesystem Watching
notify = { version = "6.1", features = ["macos_fsevent"] }
walkdir = "2.4"

# macOS Integration
accessibility-sys = "0.1"
cocoa = "0.25"
core-foundation = "0.9"
core-foundation-sys = "0.8"
objc = "0.2"

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
toml = "0.8"

# Logging & Error Handling
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
anyhow = "1.0"
thiserror = "1.0"

# System Interaction
sysinfo = "0.30"  # Process information
dirs = "5.0"      # Standard directories

# Utilities
chrono = { version = "0.4", features = ["serde"] }
regex = "1.10"
lazy_static = "1.4"
parking_lot = "0.12"  # Fast synchronization primitives
```

### Development Dependencies

```toml
[dev-dependencies]
criterion = "0.5"  # Benchmarking
proptest = "1.4"   # Property-based testing
tempfile = "3.8"   # Temporary test files
pretty_assertions = "1.4"
```

### Build Dependencies

```toml
[build-dependencies]
# For bundling resources, generating code, etc.
```

## Crate Breakdown

### UI Layer - Iced

**Purpose**: GUI framework with Elm architecture

**Key Features Used**:
- `Application` trait for main app
- `Subscription` for external events (FSEvents, terminal focus)
- `Command` for async operations
- Declarative widget composition

**Example**:
```rust
impl iced::Application for ClaudeHookerApp {
    type Message = Message;
    type Executor = iced::executor::Default;
    type Theme = iced::Theme;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        (Self::default(), Command::none())
    }

    fn title(&self) -> String {
        String::from("ClaudeHooker")
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        // Handle messages
    }

    fn subscription(&self) -> Subscription<Message> {
        // External events
    }

    fn view(&self) -> Element<Message> {
        // Render UI
    }
}
```

### Async Runtime - Tokio

**Purpose**: Async/await runtime for non-blocking operations

**Key Features Used**:
- Async file I/O
- Channel-based message passing
- Timer/interval for periodic tasks
- Multi-threaded runtime

**Example**:
```rust
#[tokio::main]
async fn main() -> Result<()> {
    let app = ClaudeHookerApp::new();
    app.run().await
}
```

### Filesystem - notify + walkdir

**notify**: Event-driven filesystem watching
- FSEvents backend on macOS (automatic)
- Watch multiple directories
- Recursive vs non-recursive modes

**walkdir**: Directory traversal for discovery
- Find all `.claude` directories
- Efficient recursive scanning
- Filter by depth, file type

**Example**:
```rust
// Watching
let mut watcher = notify::recommended_watcher(event_handler)?;
watcher.watch(path, RecursiveMode::NonRecursive)?;

// Discovering
for entry in WalkDir::new("~/src").max_depth(5) {
    if entry.file_name() == ".claude" {
        // Found Claude Code project
    }
}
```

### macOS APIs - Accessibility, Cocoa, Core Foundation

**accessibility-sys**: Low-level Accessibility API bindings
- Query focused application
- Extract window information
- UI element inspection

**cocoa**: Objective-C bridge for high-level APIs
- NSWorkspace for app notifications
- NSApplication for system integration
- Foundation classes

**core-foundation**: macOS Core Foundation types
- CFString for Objective-C strings
- CFDictionary for option passing
- Type conversions

**Example**:
```rust
unsafe {
    let system = AXUIElementCreateSystemWide();
    let mut focused_app: CFTypeRef = null_mut();
    AXUIElementCopyAttributeValue(system, kAXFocusedApplicationAttribute, &mut focused_app);
}
```

### Serialization - serde + serde_json

**Purpose**: Parse and generate JSON (settings.json, logs)

**Key Features**:
- Derive macros for automatic serialization
- Error-preserving deserialization
- Pretty printing for human-readable output
- Custom serializers for special cases

**Example**:
```rust
#[derive(Serialize, Deserialize)]
struct Settings {
    hooks: HookConfig,
    #[serde(default)]
    enabled_plugins: HashMap<String, bool>,
}

let settings: Settings = serde_json::from_str(&contents)?;
```

### Logging - tracing

**Purpose**: Structured, async-aware logging

**Key Features**:
- Spans for tracking operations
- Context-aware logging
- Multiple output formats
- Performance instrumentation

**Example**:
```rust
#[tracing::instrument]
fn parse_hook_execution(log_line: &str) -> Result<HookExecution> {
    tracing::debug!("Parsing log line");
    // ...
    tracing::info!(hook_id = ?hook.id, "Hook execution detected");
}
```

### Error Handling - anyhow + thiserror

**anyhow**: Application-level error handling
- Context preservation
- Convenient `?` operator usage
- Stack traces

**thiserror**: Library-level error types
- Custom error enums with Display
- Source error chaining
- From conversions

**Example**:
```rust
#[derive(thiserror::Error, Debug)]
enum HookError {
    #[error("Hook not found: {0}")]
    NotFound(HookId),

    #[error("Invalid hook configuration")]
    InvalidConfig(#[from] serde_json::Error),

    #[error("Failed to execute hook: {0}")]
    ExecutionFailed(String),
}

fn load_hooks() -> anyhow::Result<HookRegistry> {
    let path = get_settings_path()
        .context("Failed to locate settings file")?;

    let contents = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read {:?}", path))?;

    let settings: Settings = serde_json::from_str(&contents)
        .context("Failed to parse settings")?;

    Ok(settings.hooks)
}
```

### System - sysinfo

**Purpose**: Cross-platform system information

**Key Features Used**:
- Process enumeration
- Process tree walking
- CPU and memory usage
- Working directory extraction

**Example**:
```rust
let mut system = System::new_all();
system.refresh_all();

for (pid, process) in system.processes() {
    if process.name() == "claude" {
        println!("Found Claude Code at PID {}", pid);
        println!("CWD: {:?}", process.cwd());
    }
}
```

### Utilities

**chrono**: Date/time handling
- Timestamp parsing from logs
- Duration calculations
- Timezone-aware operations

**regex**: Pattern matching
- Log line parsing
- Hook matcher evaluation
- Path pattern matching

**lazy_static**: Global state initialization
- Compiled regex patterns
- Configuration singletons
- Resource caching

**parking_lot**: Synchronization primitives
- Faster than std::sync alternatives
- RwLock for shared state
- Mutex for exclusive access

## Build Configuration

### Cargo.toml

```toml
[package]
name = "claude-hooker"
version = "0.1.0"
edition = "2021"
authors = ["Jesse McPherson <jesse.mcpherson@gusto.com>"]

[profile.release]
opt-level = 3
lto = true           # Link-time optimization
codegen-units = 1    # Better optimization, slower compile
strip = true         # Remove debug symbols
panic = "abort"      # Smaller binary

[profile.dev]
opt-level = 0        # Fast compilation

[profile.dev.package."*"]
opt-level = 2        # Optimize dependencies even in dev

[package.metadata.bundle]
name = "ClaudeHooker"
identifier = "com.mcfearsome.claudehooker"
icon = ["assets/icon.icns"]
category = "Developer Tool"
short_description = "Monitor and manage Claude Code hooks"
copyright = "2024 Jesse McPherson"
```

### Target Platforms

**Phase 1**: macOS only (Apple Silicon + Intel)
- `aarch64-apple-darwin` (M1/M2/M3/M4)
- `x86_64-apple-darwin` (Intel Macs)

**Phase 2**: Cross-platform
- Linux (notify supports inotify)
- Windows (notify supports ReadDirectoryChangesW)

**Build Command**:
```bash
# Universal binary for macOS
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin
lipo -create \
    target/aarch64-apple-darwin/release/claude-hooker \
    target/x86_64-apple-darwin/release/claude-hooker \
    -output target/universal/claude-hooker
```

## Development Tools

### Required
- **Rust**: 1.75+ (for Iced 0.12 compatibility)
- **Xcode Command Line Tools**: For macOS APIs
- **cargo-bundle**: For app packaging

### Recommended
- **cargo-watch**: Auto-rebuild on changes
- **rust-analyzer**: LSP for IDE integration
- **cargo-flamegraph**: Performance profiling
- **cargo-bloat**: Binary size analysis

### Installation
```bash
# Required
rustup update stable
xcode-select --install
cargo install cargo-bundle

# Recommended
cargo install cargo-watch
cargo install flamegraph
cargo install cargo-bloat
```

## Performance Targets

### Binary Size
- **Target**: < 20MB (stripped release)
- **Acceptable**: < 30MB
- **Current**: TBD (to be measured)

### Memory Usage
- **Idle**: < 50MB
- **Active monitoring (1 session)**: < 100MB
- **Multiple sessions (10)**: < 200MB

### CPU Usage
- **Idle**: < 0.1%
- **Active monitoring**: < 1%
- **UI rendering**: < 5% (during animations)

### Latency
- **FSEvent to UI**: < 10ms
- **Terminal focus switch**: < 50ms
- **Hook toggle**: < 100ms

## Testing Strategy

### Unit Tests
- Hook parsing logic
- Settings file manipulation
- Log line parsing
- Path discovery algorithms

### Integration Tests
- FSEvents monitoring
- Terminal detection
- Multi-project discovery
- Settings atomic updates

### Performance Tests
- FSEvents latency benchmarks
- Memory usage under load
- Log parsing throughput
- UI rendering frame rates

### Manual Testing
- Terminal app compatibility (Warp, iTerm2, Terminal, Alacritty)
- Permission request flows
- Multi-session handling
- Error recovery

## Security Considerations

### Sandboxing
- **macOS App Sandbox**: Not initially (requires entitlements for Accessibility)
- **Future**: Investigate if sandbox compatible with required permissions

### Code Signing
- **Development**: Self-signed
- **Distribution**: Apple Developer ID signature
- **Notarization**: Required for Gatekeeper approval

### Permissions
- Request only necessary permissions
- Clear permission request dialogs
- Graceful fallback if denied
- Document why each permission is needed

## Distribution

### Phase 1: Manual Distribution
- GitHub releases with universal binary
- Instructions for Accessibility permission
- Manual installation to /Applications

### Phase 2: Homebrew Cask
```ruby
cask "claude-hooker" do
  version "0.1.0"
  sha256 "..."

  url "https://github.com/mcfearsome/ClaudeHooker/releases/download/v#{version}/ClaudeHooker.dmg"
  name "ClaudeHooker"
  desc "Monitor and manage Claude Code hooks"
  homepage "https://github.com/mcfearsome/ClaudeHooker"

  app "ClaudeHooker.app"
end
```

### Future: Mac App Store
- Requires sandbox compatibility
- More restrictive permissions
- Apple review process
