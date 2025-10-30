# ClaudeHooker Project-Local Hooks

This directory contains hooks that run ONLY when Claude Code is active in the ClaudeHooker project.

## How It Works

1. **Global Dispatcher**: `~/.claude/settings.json` contains a SessionStart hook that calls:
   ```bash
   ~/.claude/hooks/project-hook-dispatcher.sh session-start
   ```

2. **Project Detection**: The dispatcher checks for `.claude/hooks/` in the current project directory

3. **Hook Execution**: If found, it executes `.claude/hooks/<hook-type>.sh` from the project

## Available Hook Types

You can create project-local hooks for any Claude Code hook type:

- `session-start.sh` - Runs when Claude Code session starts
- `pre-tool-use.sh` - Runs before tool execution
- `post-tool-use.sh` - Runs after tool execution
- `stop.sh` - Runs when user stops Claude
- `user-prompt-submit.sh` - Runs when user submits a prompt

## Current Hooks

### `session-start.sh`
Displays a welcome message when Claude Code starts in the ClaudeHooker project.

## Creating New Project Hooks

1. Create a new script in `.claude/hooks/`:
   ```bash
   touch .claude/hooks/post-tool-use.sh
   chmod +x .claude/hooks/post-tool-use.sh
   ```

2. Add your hook logic:
   ```bash
   #!/bin/bash
   echo "🔧 ClaudeHooker: Tool execution detected"
   # Your hook logic here
   ```

3. The hook will automatically run when Claude Code is in this project

## Benefits

- **Project-Specific**: Hooks only run in this project
- **Version Controlled**: Hooks checked into git with the project
- **Team Sharing**: Other developers get the same hooks
- **No Global Pollution**: Doesn't affect other projects

## Testing

Run ClaudeHooker while working in this project - you should see project-local hooks highlighted differently in the UI.
