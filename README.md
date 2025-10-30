# ClaudeHooker

> Native macOS application for monitoring and managing Claude Code hooks in real-time

[![Rust](https://img.shields.io/badge/rust-1.75+-orange.svg)](https://www.rust-lang.org/)
[![macOS](https://img.shields.io/badge/macOS-12.0+-blue.svg)](https://www.apple.com/macos/)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

## Overview

ClaudeHooker provides real-time visibility into Claude Code hook execution with an intuitive GUI. Monitor hook performance, manage configurations, and gain insights into your Claude Code workflows.

### Key Features

- 🔍 **Real-Time Monitoring**: See hooks execute as they happen (coming in Week 2)
- 🎯 **Hook Management**: Enable/disable hooks without editing config files (coming in Week 3)
- 📊 **Performance Metrics**: Track execution time and success rates (coming in Week 5)
- 🖥️ **Terminal Detection**: Automatically switch to active project (coming in Week 4)
- 📝 **Execution History**: Search and filter hook execution logs (coming in Week 2)
- 🔐 **Audit Logging**: Track all configuration changes (coming in Week 5)

### Current Status: Week 3+ Complete ✅

**What's Working Now**:
- ✅ Real-time hook execution monitoring (FSEvents, ~1ms latency)
- ✅ Recent activity panel with clickable log viewing
- ✅ Enable/disable hooks with checkbox toggles
- ✅ Modifies settings.json with atomic backups
- ✅ Terminal detection (Warp, iTerm2, Terminal.app)
- ✅ Context persistence (remembers last project when unfocused)
- ✅ Enhanced project detection (CLAUDE.md, AGENTS.md, .git, language files)
- ✅ Session discovery (finds all active Claude Code sessions)
- ✅ **Project-Local Hooks** (NEW! - see below)

**⚠️ Important**: Hook changes require Claude Code restart to take effect. See [LIMITATIONS.md](./LIMITATIONS.md)

## Screenshots

<details>
<summary>Current UI (Milestone 1)</summary>

Shows hook registry loaded from your settings.json:
- Pre-Tool Use hooks (1 hook)
- Post-Tool Use hooks (6 hooks)
- Stop hooks (6 hooks)
- User Prompt Submit hooks (2 hooks)

</details>

## Project-Local Hooks 🆕

### What Are Project-Local Hooks?

Create hooks that **only run in specific projects** - perfect for:
- Project-specific linting/testing
- Custom build validations
- Team-shared automation
- Per-project workflow customization

### Quick Setup

```bash
# 1. Install the dispatcher (one-time setup)
./install-project-hooks.sh

# 2. Restart Claude Code to pick up changes

# 3. Create project-local hooks
mkdir -p .claude/hooks
cat > .claude/hooks/session-start.sh << 'EOF'
#!/bin/bash
echo "🎯 Welcome to My Project!"
EOF
chmod +x .claude/hooks/session-start.sh

# 4. Project hook runs automatically when Claude Code starts in this project!
```

### How It Works

1. **Global Dispatcher**: Installed in `~/.claude/settings.json` (SessionStart hook)
2. **Project Detection**: Checks for `.claude/hooks/` in current working directory
3. **Hook Execution**: Runs project-specific hooks if found
4. **Version Control**: Project hooks are checked into git

### Available Hook Types

Create any of these in your project's `.claude/hooks/`:
- `session-start.sh` - When Claude Code starts
- `pre-tool-use.sh` - Before tools execute
- `post-tool-use.sh` - After tools execute
- `stop.sh` - When Claude stops
- `user-prompt-submit.sh` - When user submits prompts

### Example: Project-Specific Testing

```bash
# .claude/hooks/post-tool-use.sh
#!/bin/bash
if [[ "$CLAUDE_TOOL" == "Write" ]] || [[ "$CLAUDE_TOOL" == "Edit" ]]; then
    cargo test --quiet
fi
```

**Documentation**: See `.claude/README.md` in any project for more details

**Uninstall**: Run `./uninstall-project-hooks.sh` to remove dispatcher

---

## Installation

### Prerequisites

- macOS 12.0 (Monterey) or later
- [Rust](https://www.rust-lang.org/tools/install) 1.75+
- Xcode Command Line Tools: `xcode-select --install`
- Python 3 (for installer - pre-installed on macOS)

### From Source

```bash
# Clone repository
git clone https://github.com/mcfearsome/ClaudeHooker.git
cd ClaudeHooker

# Install project-local hooks dispatcher (optional but recommended)
./install-project-hooks.sh

# Build and run
cargo run --release
```

### Permissions

ClaudeHooker requires:
- **Accessibility** permission (for terminal detection - coming in Week 4)
- **Full Disk Access** (if needed to read ~/.claude directory)

The application will prompt for these permissions when needed.

## Usage

1. **Launch ClaudeHooker**: Run `cargo run` or double-click the app bundle
2. **View Hooks**: See all configured hooks from your Claude Code settings
3. **Monitor Execution**: Watch hooks execute in real-time (coming Week 2)
4. **Manage Hooks**: Toggle hooks on/off as needed (coming Week 3)

## Architecture

ClaudeHooker uses event-driven architecture with macOS native APIs:

- **FSEvents API**: Filesystem monitoring (~1ms latency, not polling)
- **Accessibility API**: Terminal detection without screen recording
- **Iced Framework**: Elm architecture for predictable state management
- **Rust**: Memory-safe, high-performance native application

**Learn more**: See [claudedocs/ARCHITECTURE.md](./claudedocs/ARCHITECTURE.md)

## Development

### Quick Start

```bash
# Install dependencies
cargo build

# Run in development mode
cargo run

# Run tests
cargo test

# Check code (fast)
cargo check
```

### Project Structure

```
src/
├── main.rs           # Entry point
├── app.rs            # Iced application
├── hooks/            # Hook models and parsing
├── filesystem/       # FSEvents monitoring (Week 2)
├── terminal/         # Terminal detection (Week 4)
└── ui/               # UI components (ongoing)

claudedocs/           # Comprehensive planning docs
├── ARCHITECTURE.md
├── MACOS_INTEGRATION.md
├── TECH_STACK.md
└── ... (7 total docs)
```

**Developer Guide**: See [claudedocs/QUICKSTART.md](./claudedocs/QUICKSTART.md)

## Documentation

📚 **Comprehensive documentation available in [claudedocs/](./claudedocs/)**

- [Architecture Overview](./claudedocs/ARCHITECTURE.md) - System design and components
- [macOS Integration](./claudedocs/MACOS_INTEGRATION.md) - Platform-specific implementation
- [Tech Stack](./claudedocs/TECH_STACK.md) - Dependencies and tools
- [Requirements](./claudedocs/REQUIREMENTS.md) - Functional specifications
- [Roadmap](./claudedocs/IMPLEMENTATION_ROADMAP.md) - Development timeline
- [Quick Start](./claudedocs/QUICKSTART.md) - Developer onboarding

## Roadmap

### Phase 1: Core Monitoring (Weeks 1-4) ⏳
- [x] Week 1: Foundation (✅ Complete!)
- [ ] Week 2: Real-time monitoring
- [ ] Week 3: Hook management
- [ ] Week 4: macOS integration

### Phase 2: Terminal Integration (Weeks 5-6)
- [ ] Terminal detection with Accessibility API
- [ ] Multi-project support
- [ ] Context-aware views

### Phase 3: Advanced Features (Weeks 7-8)
- [ ] Performance metrics dashboard
- [ ] Audit logging
- [ ] Alert system
- [ ] Hook templates

### Phase 4: Distribution (Week 9)
- [ ] Code signing and notarization
- [ ] Homebrew formula
- [ ] Public release

**Full Roadmap**: See [claudedocs/IMPLEMENTATION_ROADMAP.md](./claudedocs/IMPLEMENTATION_ROADMAP.md)

## Technology

- **Language**: Rust 1.75+
- **GUI**: [Iced](https://iced.rs/) 0.12 (Elm architecture)
- **Filesystem**: [notify](https://docs.rs/notify/) with FSEvents backend
- **macOS APIs**: accessibility-sys, cocoa, core-foundation
- **Async**: Tokio runtime
- **Serialization**: serde, serde_json

**Tech Details**: See [claudedocs/TECH_STACK.md](./claudedocs/TECH_STACK.md)

## Performance

**Target Performance** (measured at Milestone 1):
- ⚡ Startup: ~1 second
- 💾 Memory: ~100MB idle
- 🔋 CPU: <0.1% idle, <1% active monitoring
- 📦 Binary: ~10MB debug, 5-8MB release (estimated)

## Contributing

Contributions welcome! Please read:
1. [ARCHITECTURE.md](./claudedocs/ARCHITECTURE.md) - Understand the system
2. [QUICKSTART.md](./claudedocs/QUICKSTART.md) - Set up development environment
3. Open an issue to discuss major changes

### Development Workflow

1. Fork the repository
2. Create feature branch: `git checkout -b feature/my-feature`
3. Make changes with tests
4. Run checks: `cargo test && cargo clippy`
5. Format: `cargo fmt`
6. Submit pull request

## License

TBD (MIT or Apache 2.0)

## Acknowledgments

- Built for [Claude Code](https://www.anthropic.com/) users
- Inspired by the need for hook visibility
- Planning assisted by Claude in plan mode

## Contact

- **GitHub Issues**: Bug reports and feature requests
- **Discussions**: Questions and ideas

---

**Status**: Foundation complete (Milestone 1) ✅
**Next Release**: v0.1.0-alpha (after Week 4)
**Last Updated**: 2024-10-29
