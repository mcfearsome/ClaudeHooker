# Quick Start Guide

## Overview

This guide will help you understand the ClaudeHooker project architecture and get started with development.

## What is ClaudeHooker?

ClaudeHooker is a native macOS application that monitors and manages Claude Code hooks in real-time. It provides visibility into hook execution, performance metrics, and configuration management.

## Key Concepts

### Claude Code Hooks

Claude Code supports lifecycle hooks that execute at specific points:
- **SessionStart**: When a Claude Code session begins
- **UserPromptSubmit**: When user submits a prompt
- **PreToolUse**: Before Claude uses a tool (Read, Write, Bash, etc.)
- **PostToolUse**: After Claude uses a tool
- **Stop**: When a session ends
- **SubagentStop**: When a subagent completes

### Hook Configuration

Hooks are configured in `~/.claude/settings.json`:

```json
{
  "hooks": {
    "PostToolUse": [
      {
        "matcher": "Write|Edit|MultiEdit",
        "hooks": [
          {
            "type": "command",
            "command": "claudekit-hooks run lint-changed"
          }
        ]
      }
    ]
  }
}
```

### Debug Logs

Claude Code writes execution details to `~/.claude/debug/{session-id}.txt`. These logs include hook execution events, which ClaudeHooker parses for real-time monitoring.

## Architecture Overview

```
┌─────────────────────────────────────────────────────────┐
│                    ClaudeHooker App                     │
│                                                         │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐ │
│  │ Hook Registry│  │  Execution   │  │   Terminal   │ │
│  │   Display    │  │   Tracker    │  │   Detector   │ │
│  └──────────────┘  └──────────────┘  └──────────────┘ │
└─────────────────────────────────────────────────────────┘
         │                    │                   │
         ▼                    ▼                   ▼
┌──────────────┐    ┌──────────────┐    ┌──────────────┐
│settings.json │    │ debug logs   │    │Accessibility │
│  (config)    │    │ (execution)  │    │     API      │
└──────────────┘    └──────────────┘    └──────────────┘
```

### Core Components

1. **Filesystem Monitoring**: FSEvents-based watching of Claude Code directories
2. **Hook Registry**: Parsed representation of settings.json
3. **Execution Tracker**: Real-time hook execution monitoring from logs
4. **Terminal Detector**: macOS Accessibility API for active terminal detection
5. **UI Layer**: Iced framework for declarative, reactive UI

## Directory Structure

```
ClaudeHooker/
├── claudedocs/              # Planning documentation
│   ├── ARCHITECTURE.md      # System architecture
│   ├── MACOS_INTEGRATION.md # macOS-specific implementation
│   ├── TECH_STACK.md        # Dependencies and tech choices
│   ├── IMPLEMENTATION_ROADMAP.md
│   └── REQUIREMENTS.md      # Functional requirements
│
├── src/
│   ├── main.rs              # Application entry point
│   ├── app.rs               # Iced Application implementation
│   ├── filesystem/          # FSEvents monitoring
│   ├── hooks/               # Hook registry and parsing
│   ├── terminal/            # Terminal detection
│   ├── ui/                  # UI components and views
│   └── utils/               # Shared utilities
│
├── Cargo.toml               # Dependencies and build config
└── README.md                # User-facing documentation
```

## Development Prerequisites

### Required

1. **Rust** (1.75+)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Xcode Command Line Tools**
   ```bash
   xcode-select --install
   ```

3. **cargo-bundle** (for app packaging)
   ```bash
   cargo install cargo-bundle
   ```

### Recommended

```bash
# Auto-rebuild on changes
cargo install cargo-watch

# Performance profiling
cargo install flamegraph

# Binary size analysis
cargo install cargo-bloat
```

## Getting Started

### 1. Clone and Build

```bash
git clone https://github.com/mcfearsome/ClaudeHooker.git
cd ClaudeHooker
cargo build
```

### 2. Run in Development

```bash
cargo run
```

Or with auto-rebuild:
```bash
cargo watch -x run
```

### 3. Run Tests

```bash
# All tests
cargo test

# Specific module
cargo test filesystem::tests

# With output
cargo test -- --nocapture
```

### 4. Build Release Binary

```bash
cargo build --release
```

### 5. Create .app Bundle

```bash
cargo bundle --release
open target/release/bundle/osx/ClaudeHooker.app
```

## Key Implementation Files

### Entry Point: `src/main.rs`

```rust
use iced::{Application, Settings};

mod app;

fn main() -> iced::Result {
    tracing_subscriber::fmt::init();

    app::ClaudeHookerApp::run(Settings {
        window: iced::window::Settings {
            size: (1200, 800),
            min_size: Some((800, 600)),
            ..Default::default()
        },
        ..Default::default()
    })
}
```

### Application: `src/app.rs`

```rust
use iced::{Application, Command, Element, Subscription};

pub struct ClaudeHookerApp {
    hook_registry: HookRegistry,
    active_sessions: HashMap<SessionId, Session>,
    // ... other fields
}

#[derive(Debug, Clone)]
pub enum Message {
    FileSystemEvent(FSEvent),
    TerminalActivated(TerminalContext),
    ToggleHook(HookId),
    // ... other messages
}

impl Application for ClaudeHookerApp {
    type Message = Message;
    type Executor = iced::executor::Default;

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch(vec![
            filesystem_events().map(Message::FileSystemEvent),
            terminal_focus_events().map(Message::TerminalActivated),
        ])
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::FileSystemEvent(event) => {
                // Handle filesystem changes
            }
            Message::ToggleHook(hook_id) => {
                // Toggle hook enabled state
            }
            // ... other handlers
        }
        Command::none()
    }

    fn view(&self) -> Element<Message> {
        // Render UI
    }
}
```

## Common Development Tasks

### Adding a New Hook Type

1. Update `HookType` enum in `src/hooks/types.rs`
2. Add parsing logic in `src/hooks/parser.rs`
3. Update UI in `src/ui/hook_list.rs`
4. Add tests in `src/hooks/tests.rs`

### Adding Terminal Support

1. Implement detection in `src/terminal/detectors/`
2. Add terminal name to `is_terminal_app()`
3. Implement `extract_pwd()` for the terminal
4. Test with actual terminal application
5. Document in `MACOS_INTEGRATION.md`

### Improving Performance

1. **Profile**: `cargo flamegraph -- [args]`
2. **Identify bottlenecks**: Look for hot paths in flamegraph
3. **Optimize**: Reduce allocations, use efficient algorithms
4. **Benchmark**: `cargo bench` (if benchmarks exist)
5. **Verify**: Re-profile to confirm improvement

## Debugging

### Enable Debug Logging

```bash
RUST_LOG=debug cargo run
```

### Specific Module Logging

```bash
RUST_LOG=claude_hooker::filesystem=trace cargo run
```

### Attach Debugger (VS Code)

```json
// .vscode/launch.json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "lldb",
      "request": "launch",
      "name": "Debug ClaudeHooker",
      "cargo": {
        "args": ["build", "--bin=claude-hooker"]
      },
      "args": [],
      "cwd": "${workspaceFolder}"
    }
  ]
}
```

## Testing Strategy

### Unit Tests

Test individual functions and small units:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hook_config() {
        let json = r#"{"type": "command", "command": "echo test"}"#;
        let hook = parse_hook(json).unwrap();
        assert_eq!(hook.command, "echo test");
    }
}
```

### Integration Tests

Test component interactions in `tests/`:
```rust
// tests/integration_test.rs
#[test]
fn test_fsevent_detection() {
    let tempdir = tempfile::tempdir().unwrap();
    // Create watcher, trigger event, verify detection
}
```

### Manual Testing

1. Run ClaudeHooker
2. Open terminal (Warp/iTerm2/Terminal)
3. Start Claude Code session
4. Execute hooks
5. Verify ClaudeHooker displays execution

## Common Issues

### Permission Errors

**Problem**: Can't read ~/.claude directory

**Solution**: Grant Full Disk Access in System Preferences > Security & Privacy

### Accessibility Permission

**Problem**: Terminal detection not working

**Solution**: Grant Accessibility permission when prompted

### FSEvents Not Firing

**Problem**: File changes not detected

**Solution**:
- Verify paths are absolute
- Check directory exists
- Ensure notify crate uses FSEvents backend (automatic on macOS)

## Next Steps

1. **Read Architecture**: `claudedocs/ARCHITECTURE.md` for system design
2. **Review Requirements**: `claudedocs/REQUIREMENTS.md` for features
3. **Check Roadmap**: `claudedocs/IMPLEMENTATION_ROADMAP.md` for timeline
4. **Study macOS Integration**: `claudedocs/MACOS_INTEGRATION.md` for platform specifics
5. **Understand Tech Stack**: `claudedocs/TECH_STACK.md` for dependencies

## Contributing

### Before Starting

1. Read all documentation in `claudedocs/`
2. Review open issues on GitHub
3. Discuss major changes in issues first

### Development Workflow

1. Create feature branch: `git checkout -b feature/my-feature`
2. Implement with tests
3. Run tests: `cargo test`
4. Run clippy: `cargo clippy -- -D warnings`
5. Format code: `cargo fmt`
6. Commit: `git commit -m "Add my feature"`
7. Push: `git push origin feature/my-feature`
8. Create pull request

### Code Style

- Follow Rust standard style (enforced by rustfmt)
- Write doc comments for public APIs
- Add unit tests for new functionality
- Keep functions small and focused
- Use descriptive variable names

## Resources

### Documentation
- [Iced Book](https://book.iced.rs/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [notify Crate Docs](https://docs.rs/notify/)
- [macOS Accessibility API](https://developer.apple.com/documentation/accessibility)

### Community
- GitHub Issues: Report bugs and request features
- Discussions: Ask questions and share ideas

### Tools
- [rust-analyzer](https://rust-analyzer.github.io/): IDE support
- [cargo-watch](https://github.com/watchexec/cargo-watch): Auto-rebuild
- [flamegraph](https://github.com/flamegraph-rs/flamegraph): Performance profiling
