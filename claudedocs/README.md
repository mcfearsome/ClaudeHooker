# ClaudeHooker Documentation

## Project Overview

**ClaudeHooker** is a native macOS application written in Rust that provides real-time monitoring and management of Claude Code hooks. It offers visibility into hook execution, performance metrics, audit logging, and terminal-aware project switching.

### Key Features (Planned)

- ✅ Real-time hook execution monitoring
- ✅ Enable/disable hooks without editing config files
- ✅ Terminal detection with automatic project switching
- ✅ Performance metrics and statistics
- ✅ Execution history and log viewer
- ✅ Audit logging for configuration changes
- ✅ Multi-project support (100+ projects)

### Technology Stack

- **Language**: Rust (1.75+)
- **GUI Framework**: Iced (Elm architecture)
- **Filesystem Monitoring**: FSEvents API (macOS native)
- **Terminal Detection**: Accessibility API + NSWorkspace
- **Platform**: macOS 12.0+ (Monterey or later)

---

## Documentation Index

### Planning Documents

#### 📋 [REQUIREMENTS.md](./REQUIREMENTS.md)
**Purpose**: Functional and non-functional requirements specification

**Key Sections**:
- User stories with acceptance criteria
- Functional requirements (FR-1 through FR-9)
- Non-functional requirements (performance, reliability, security)
- Success metrics and constraints
- Out of scope features

**Read if**: You want to understand what ClaudeHooker should do and why

---

#### 🏗️ [ARCHITECTURE.md](./ARCHITECTURE.md)
**Purpose**: System architecture and design decisions

**Key Sections**:
- High-level architecture diagram
- Core component descriptions
- Event flow diagrams
- Data models and state management
- Performance characteristics
- Future enhancement plans

**Read if**: You want to understand how ClaudeHooker works internally

---

#### 🍎 [MACOS_INTEGRATION.md](./MACOS_INTEGRATION.md)
**Purpose**: macOS-specific implementation details

**Key Sections**:
- FSEvents API integration with code examples
- Accessibility API for terminal detection
- NSWorkspace notifications
- Terminal-specific detection strategies (Warp, iTerm2, Terminal.app, Alacritty/Kitty)
- Rust crate integration examples
- Performance benchmarks
- Troubleshooting guide

**Read if**: You're implementing macOS-specific features or debugging platform issues

---

#### 🛠️ [TECH_STACK.md](./TECH_STACK.md)
**Purpose**: Dependencies, crates, and tooling choices

**Key Sections**:
- Complete dependency list with rationale
- Crate-by-crate breakdown with examples
- Build configuration
- Performance targets
- Testing strategy
- Distribution methods

**Read if**: You're setting up the project or evaluating technical choices

---

#### 🗺️ [IMPLEMENTATION_ROADMAP.md](./IMPLEMENTATION_ROADMAP.md)
**Purpose**: Development timeline and milestones

**Key Sections**:
- Phase breakdown (4 phases over 8 weeks)
- Week-by-week detailed plan with daily tasks
- Success criteria per phase
- Risk management
- Future roadmap (v1.1, v1.2, v2.0, v3.0)

**Read if**: You want to know when features will be implemented or how to contribute

---

#### 🚀 [QUICKSTART.md](./QUICKSTART.md)
**Purpose**: Get started with development quickly

**Key Sections**:
- Key concepts (hooks, debug logs, architecture)
- Directory structure
- Development prerequisites
- Common development tasks
- Debugging techniques
- Testing strategy
- Contributing guidelines

**Read if**: You're new to the project and want to start coding

---

## Quick Reference

### Project Goals

**Primary Goal**: Provide real-time visibility and control over Claude Code hooks

**Why This Matters**:
- Hooks enhance Claude Code workflows but lack visibility
- Configuration errors go unnoticed until execution
- Performance impact of hooks is hidden
- Debugging hook issues requires manual log parsing

**Solution**: Native macOS app that bridges the visibility gap

### Technical Approach

**Core Innovation**: Event-driven architecture using macOS native APIs

```
FSEvents (filesystem changes)
    ↓
Parse debug logs in real-time
    ↓
Update UI immediately (< 10ms latency)

Accessibility API (terminal focus)
    ↓
Extract working directory
    ↓
Switch to project-specific view
```

**Why This Works**:
- FSEvents provides sub-millisecond filesystem change notifications
- No polling overhead (< 0.1% CPU usage)
- Accessibility API gives instant terminal context
- Iced provides efficient, declarative UI updates

### Architecture Highlights

**Layered Design**:
1. **Filesystem Layer**: FSEvents watching Claude Code directories
2. **Terminal Layer**: Accessibility API for active terminal detection
3. **Hook Layer**: Registry management and execution tracking
4. **State Layer**: Centralized application state (Elm architecture)
5. **UI Layer**: Iced declarative rendering

**Key Patterns**:
- **Event-Driven**: All monitoring uses native OS events, not polling
- **Declarative UI**: Iced's Elm architecture for predictable state updates
- **Atomic Updates**: Settings modifications are atomic to prevent corruption
- **Efficient Parsing**: Stream-based log parsing, not full file reads
- **Context-Aware**: Automatically switches to active project

### Development Phases

```
Phase 1 (Weeks 1-4): Core Monitoring
└─ FSEvents, hook registry, real-time execution, enable/disable

Phase 2 (Weeks 5-6): Terminal Integration
└─ Terminal detection, multi-project support, context switching

Phase 3 (Weeks 7-8): Advanced Features
└─ Performance metrics, audit logging, alerts, templates

Phase 4 (Week 9): Distribution
└─ Code signing, notarization, Homebrew formula, documentation
```

### Key Design Decisions

#### Decision: Iced (not egui/gpui/Tauri)
**Rationale**: Elm architecture provides clean state management, Rust-native, mature

#### Decision: FSEvents (not polling)
**Rationale**: Sub-millisecond latency, minimal CPU usage, kernel-level efficiency

#### Decision: Accessibility API (not screen recording)
**Rationale**: No Screen Recording permission required, instant notifications, direct metadata access

#### Decision: Rust (not Swift/Objective-C/TypeScript)
**Rationale**: Memory safety, performance, cross-platform future, modern tooling

#### Decision: Read-only monitoring (Phase 1)
**Rationale**: Simplest approach, no risk of interfering with Claude Code, faster MVP

---

## Getting Started

### For Contributors

1. **Read**: [QUICKSTART.md](./QUICKSTART.md) - Development setup and workflow
2. **Understand**: [ARCHITECTURE.md](./ARCHITECTURE.md) - How it works
3. **Plan**: [IMPLEMENTATION_ROADMAP.md](./IMPLEMENTATION_ROADMAP.md) - What to work on
4. **Build**: Follow QUICKSTART instructions to run locally

### For Architects

1. **Read**: [REQUIREMENTS.md](./REQUIREMENTS.md) - What and why
2. **Review**: [ARCHITECTURE.md](./ARCHITECTURE.md) - Design decisions
3. **Evaluate**: [TECH_STACK.md](./TECH_STACK.md) - Technical choices
4. **Assess**: [MACOS_INTEGRATION.md](./MACOS_INTEGRATION.md) - Platform specifics

### For Project Managers

1. **Understand**: [REQUIREMENTS.md](./REQUIREMENTS.md) - Scope and goals
2. **Track**: [IMPLEMENTATION_ROADMAP.md](./IMPLEMENTATION_ROADMAP.md) - Timeline
3. **Measure**: Success criteria in REQUIREMENTS.md
4. **Risk**: Risk management in IMPLEMENTATION_ROADMAP.md

---

## Key Insights from Planning

### Technical Insights

1. **macOS FSEvents is superior to polling**: Kernel-level notifications with ~1ms latency vs 50-150ms polling with 2-5% CPU overhead

2. **Accessibility API avoids Screen Recording permission**: Critical for user trust and performance (no image processing overhead)

3. **Terminal-specific detection is necessary**: Each terminal (Warp, iTerm2, Terminal.app) requires different approaches for working directory extraction

4. **Atomic settings updates are critical**: Must never corrupt settings.json, requires backup-modify-rollback pattern

5. **Stream-based log parsing is essential**: Full file reads don't scale for 100MB+ debug logs

### Product Insights

1. **Hooks are powerful but opaque**: Users have no visibility into what's happening

2. **Performance impact is hidden**: Slow hooks can degrade Claude Code experience without user awareness

3. **Multi-project workflow is common**: Developers work on 5-10 projects, need quick context switching

4. **Terminal detection enables automation**: No manual project selection, reduces cognitive load

5. **Audit logging builds trust**: Users want to know what changed and when

### Architecture Insights

1. **Elm architecture fits perfectly**: Hook execution and terminal focus are discrete events that map cleanly to messages

2. **Read-only Phase 1 is sufficient**: Provides value without risk of interfering with Claude Code

3. **Event-driven architecture scales**: Can handle 100+ projects and 10+ concurrent sessions efficiently

4. **Rust + Iced = good developer experience**: Type safety catches errors at compile time, no runtime surprises

5. **Native APIs beat abstraction**: Direct use of FSEvents and Accessibility API provides best performance

---

## Success Metrics

### Technical Success
- ✅ FSEvents detection < 10ms latency
- ✅ CPU usage < 1% during monitoring
- ✅ Memory usage < 100MB for 10 sessions
- ✅ Zero settings corruption incidents
- ✅ Terminal detection > 95% accuracy

### User Success
- ✅ Installation < 5 minutes
- ✅ No manual configuration required
- ✅ Intuitive UI (no documentation needed)
- ✅ 50+ GitHub stars in 3 months
- ✅ >80% user satisfaction

### Project Success
- ✅ MVP delivered in 8 weeks
- ✅ Zero critical bugs at launch
- ✅ Clean, maintainable codebase
- ✅ >80% test coverage
- ✅ Active community engagement

---

## Risks and Mitigations

### Technical Risks

| Risk | Mitigation |
|------|------------|
| Accessibility permission denied | Fallback to process-only detection |
| FSEvents high latency | Aggressive optimization, consider alternatives |
| Settings.json corruption | Atomic updates, automatic backups |
| Terminal detection fails | Generic fallback using process tree |

### Schedule Risks

| Risk | Mitigation |
|------|------------|
| Iced learning curve | Allocate extra time, start simple |
| macOS API complexity | Prototype early, iterate |
| Scope creep | Strict MVP adherence |
| Testing takes longer | Begin testing early |

---

## Future Vision

### v1.x: Enhanced Monitoring
- Hook creation wizard
- Configuration editor
- Performance profiling
- Hook debugging

### v2.0: Bidirectional Communication
- IPC with Claude Code
- Hook interception (approve/block)
- Real-time hook modification
- Deep debugging capabilities

### v3.0: Multi-Platform & Collaboration
- Linux and Windows support
- Remote monitoring
- Team hook sharing
- Community marketplace

---

## Contact & Contributing

- **GitHub**: https://github.com/mcfearsome/ClaudeHooker
- **Issues**: Report bugs and request features
- **Discussions**: Ask questions and share ideas
- **Contributing**: See [QUICKSTART.md](./QUICKSTART.md) for guidelines

---

## License

TBD (MIT or Apache 2.0)

---

## Acknowledgments

**Planning assisted by**: Claude (Anthropic) in plan mode
**Inspired by**: The need for better hook visibility in Claude Code workflows
**Built for**: Developers who want to maximize their Claude Code productivity

---

**Last Updated**: 2024-10-29
**Status**: Planning Phase Complete, Ready for Implementation
