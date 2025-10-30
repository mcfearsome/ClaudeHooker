#!/bin/bash
# ClaudeHooker Project-Local Hooks Installer
# Installs the global dispatcher needed for project-local hooks to work

set -e

CLAUDE_DIR="$HOME/.claude"
HOOKS_DIR="$CLAUDE_DIR/hooks"
SETTINGS_FILE="$CLAUDE_DIR/settings.json"
DISPATCHER_SCRIPT="$HOOKS_DIR/project-hook-dispatcher.sh"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "🎯 ClaudeHooker: Project-Local Hooks Installer"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# Step 1: Check prerequisites
echo "📋 Checking prerequisites..."

if [[ ! -d "$CLAUDE_DIR" ]]; then
    echo -e "${RED}❌ Error: ~/.claude directory not found${NC}"
    echo "   Claude Code doesn't appear to be installed."
    exit 1
fi

if [[ ! -f "$SETTINGS_FILE" ]]; then
    echo -e "${RED}❌ Error: ~/.claude/settings.json not found${NC}"
    echo "   Run Claude Code at least once to create settings.json"
    exit 1
fi

echo -e "${GREEN}✅ Claude Code installation found${NC}"
echo ""

# Step 2: Create hooks directory if needed
echo "📁 Setting up hooks directory..."

if [[ ! -d "$HOOKS_DIR" ]]; then
    mkdir -p "$HOOKS_DIR"
    echo -e "${GREEN}✅ Created $HOOKS_DIR${NC}"
else
    echo -e "${BLUE}ℹ️  Hooks directory already exists${NC}"
fi

echo ""

# Step 3: Install dispatcher script
echo "📝 Installing project hook dispatcher..."

if [[ -f "$DISPATCHER_SCRIPT" ]]; then
    echo -e "${YELLOW}⚠️  Dispatcher script already exists${NC}"
    echo "   Backing up to project-hook-dispatcher.sh.backup"
    cp "$DISPATCHER_SCRIPT" "$DISPATCHER_SCRIPT.backup"
fi

cat > "$DISPATCHER_SCRIPT" << 'DISPATCHER_EOF'
#!/bin/bash
# Project-Local Hook Dispatcher
# Looks for and executes project-specific hooks in .claude/hooks/
#
# Usage: project-hook-dispatcher.sh <hook-type>
# Example: project-hook-dispatcher.sh session-start

HOOK_TYPE="${1:-session-start}"
PROJECT_HOOKS_DIR="$PWD/.claude/hooks"

# Check if project has local hooks directory
if [[ ! -d "$PROJECT_HOOKS_DIR" ]]; then
    # No project-local hooks, exit silently
    exit 0
fi

# Look for hook file matching the type
HOOK_FILE="$PROJECT_HOOKS_DIR/${HOOK_TYPE}.sh"

if [[ -f "$HOOK_FILE" && -x "$HOOK_FILE" ]]; then
    echo "🔹 Running project-local hook: $HOOK_FILE"
    "$HOOK_FILE"
else
    # Hook file doesn't exist or isn't executable
    exit 0
fi
DISPATCHER_EOF

chmod +x "$DISPATCHER_SCRIPT"
echo -e "${GREEN}✅ Dispatcher installed at $DISPATCHER_SCRIPT${NC}"
echo ""

# Step 4: Update settings.json
echo "⚙️  Updating Claude Code settings.json..."

# Backup settings.json
cp "$SETTINGS_FILE" "$SETTINGS_FILE.backup-$(date +%Y%m%d_%H%M%S)"
echo -e "${BLUE}ℹ️  Created backup: $SETTINGS_FILE.backup-$(date +%Y%m%d_%H%M%S)${NC}"

# Check if SessionStart dispatcher already exists
if grep -q "project-hook-dispatcher.sh session-start" "$SETTINGS_FILE"; then
    echo -e "${YELLOW}⚠️  SessionStart dispatcher already configured${NC}"
else
    # Use Python to safely update JSON for ALL hook types
    python3 << 'PYTHON_EOF'
import json
import sys

settings_file = sys.argv[1]

# Read current settings
with open(settings_file, 'r') as f:
    settings = json.load(f)

# Ensure hooks section exists
if 'hooks' not in settings:
    settings['hooks'] = {}

# Install dispatcher for all hook types
hook_types = [
    ('SessionStart', 'session-start'),
    ('UserPromptSubmit', 'user-prompt-submit'),
    ('PreToolUse', 'pre-tool-use'),
    ('PostToolUse', 'post-tool-use'),
    ('Stop', 'stop'),
    ('SubagentStop', 'subagent-stop'),
]

installed_count = 0

for hook_type, script_arg in hook_types:
    # Ensure hook type array exists
    if hook_type not in settings['hooks']:
        settings['hooks'][hook_type] = []

    # Check if dispatcher already exists for this type
    dispatcher_cmd = f"~/.claude/hooks/project-hook-dispatcher.sh {script_arg}"

    already_exists = any(
        hook.get('command') == dispatcher_cmd
        for matcher in settings['hooks'][hook_type]
        for hook in matcher.get('hooks', [])
    )

    if not already_exists:
        # Add dispatcher hook
        settings['hooks'][hook_type].append({
            "matcher": "*",
            "hooks": [{
                "type": "command",
                "command": dispatcher_cmd
            }]
        })
        installed_count += 1

# Write updated settings
with open(settings_file, 'w') as f:
    json.dump(settings, f, indent=2)

if installed_count > 0:
    print(f"✅ Added {installed_count} dispatcher hook(s) to settings.json")
else:
    print("ℹ️  All dispatchers already configured")

PYTHON_EOF
    python3 -c "import sys; sys.exit(0)" "$SETTINGS_FILE"
fi

echo ""

# Step 5: Verify installation
echo "🔍 Verifying installation..."

CHECKS_PASSED=0
CHECKS_TOTAL=3

if [[ -f "$DISPATCHER_SCRIPT" && -x "$DISPATCHER_SCRIPT" ]]; then
    echo -e "${GREEN}✅ Dispatcher script exists and is executable${NC}"
    ((CHECKS_PASSED++))
else
    echo -e "${RED}❌ Dispatcher script missing or not executable${NC}"
fi

if grep -q "project-hook-dispatcher.sh" "$SETTINGS_FILE"; then
    echo -e "${GREEN}✅ Settings.json updated${NC}"
    ((CHECKS_PASSED++))
else
    echo -e "${RED}❌ Settings.json not updated${NC}"
fi

if jq empty "$SETTINGS_FILE" 2>/dev/null; then
    echo -e "${GREEN}✅ Settings.json is valid JSON${NC}"
    ((CHECKS_PASSED++))
else
    echo -e "${RED}❌ Settings.json is not valid JSON - restoring backup${NC}"
    # Restore most recent backup
    LATEST_BACKUP=$(ls -t "$SETTINGS_FILE.backup-"* 2>/dev/null | head -1)
    if [[ -n "$LATEST_BACKUP" ]]; then
        cp "$LATEST_BACKUP" "$SETTINGS_FILE"
        echo -e "${YELLOW}⚠️  Restored from: $LATEST_BACKUP${NC}"
    fi
fi

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

if [[ $CHECKS_PASSED -eq $CHECKS_TOTAL ]]; then
    echo -e "${GREEN}✅ Installation successful! ($CHECKS_PASSED/$CHECKS_TOTAL checks passed)${NC}"
    echo ""
    echo "📚 Next Steps:"
    echo "   1. Restart Claude Code to pick up the new SessionStart hook"
    echo "   2. Create project-local hooks in any project:"
    echo "      mkdir -p .claude/hooks"
    echo "      echo '#!/bin/bash' > .claude/hooks/session-start.sh"
    echo "      echo 'echo \"Welcome to my project!\"' >> .claude/hooks/session-start.sh"
    echo "      chmod +x .claude/hooks/session-start.sh"
    echo ""
    echo "   3. Run ClaudeHooker to monitor your project-local hooks!"
    echo ""
    echo "📖 See .claude/README.md in any project for more details"
else
    echo -e "${RED}❌ Installation incomplete ($CHECKS_PASSED/$CHECKS_TOTAL checks passed)${NC}"
    echo "   Please review errors above and try again"
    exit 1
fi

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
