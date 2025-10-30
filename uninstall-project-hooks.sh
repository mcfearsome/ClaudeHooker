#!/bin/bash
# ClaudeHooker Project-Local Hooks Uninstaller
# Removes the global dispatcher for project-local hooks

set -e

CLAUDE_DIR="$HOME/.claude"
HOOKS_DIR="$CLAUDE_DIR/hooks"
SETTINGS_FILE="$CLAUDE_DIR/settings.json"
DISPATCHER_SCRIPT="$HOOKS_DIR/project-hook-dispatcher.sh"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "🗑️  ClaudeHooker: Project-Local Hooks Uninstaller"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# Confirmation
echo -e "${YELLOW}⚠️  This will remove:${NC}"
echo "   - SessionStart dispatcher hook from settings.json"
echo "   - Dispatcher script from ~/.claude/hooks/"
echo ""
echo -e "${YELLOW}⚠️  Project-local hooks will no longer execute${NC}"
echo ""
read -p "Continue? (y/N): " -n 1 -r
echo ""

if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    echo "❌ Uninstall cancelled"
    exit 0
fi

echo ""

# Backup settings.json
if [[ -f "$SETTINGS_FILE" ]]; then
    BACKUP_FILE="$SETTINGS_FILE.backup-before-uninstall-$(date +%Y%m%d_%H%M%S)"
    cp "$SETTINGS_FILE" "$BACKUP_FILE"
    echo -e "${BLUE}ℹ️  Created backup: $BACKUP_FILE${NC}"
fi

# Remove dispatcher from settings.json
echo "📝 Updating settings.json..."

python3 << 'PYTHON_EOF'
import json
import sys

settings_file = sys.argv[1]

try:
    with open(settings_file, 'r') as f:
        settings = json.load(f)

    if 'hooks' in settings and 'SessionStart' in settings['hooks']:
        # Remove dispatcher entries
        dispatcher_cmd = "~/.claude/hooks/project-hook-dispatcher.sh session-start"

        original_count = sum(
            len(matcher.get('hooks', []))
            for matcher in settings['hooks']['SessionStart']
        )

        # Filter out dispatcher hooks
        settings['hooks']['SessionStart'] = [
            {
                **matcher,
                'hooks': [
                    hook for hook in matcher.get('hooks', [])
                    if hook.get('command') != dispatcher_cmd
                ]
            }
            for matcher in settings['hooks']['SessionStart']
        ]

        # Remove empty matchers
        settings['hooks']['SessionStart'] = [
            matcher for matcher in settings['hooks']['SessionStart']
            if matcher.get('hooks')
        ]

        new_count = sum(
            len(matcher.get('hooks', []))
            for matcher in settings['hooks']['SessionStart']
        )

        with open(settings_file, 'w') as f:
            json.dump(settings, f, indent=2)

        if original_count > new_count:
            print(f"✅ Removed {original_count - new_count} dispatcher hook(s)")
        else:
            print("ℹ️  Dispatcher not found in settings.json")
    else:
        print("ℹ️  No SessionStart hooks found")

except Exception as e:
    print(f"❌ Error updating settings.json: {e}")
    sys.exit(1)

PYTHON_EOF

python3 -c "import sys; sys.exit(0)" "$SETTINGS_FILE"

# Remove dispatcher script
echo ""
echo "🗑️  Removing dispatcher script..."

if [[ -f "$DISPATCHER_SCRIPT" ]]; then
    # Backup before removing
    if [[ -f "$DISPATCHER_SCRIPT.backup" ]]; then
        rm "$DISPATCHER_SCRIPT.backup"
    fi
    cp "$DISPATCHER_SCRIPT" "$DISPATCHER_SCRIPT.backup"
    rm "$DISPATCHER_SCRIPT"
    echo -e "${GREEN}✅ Removed $DISPATCHER_SCRIPT${NC}"
    echo -e "${BLUE}ℹ️  Backup saved: $DISPATCHER_SCRIPT.backup${NC}"
else
    echo -e "${YELLOW}⚠️  Dispatcher script not found${NC}"
fi

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo -e "${GREEN}✅ Uninstall complete!${NC}"
echo ""
echo "📚 Note: Project-local hooks in individual projects still exist"
echo "   but will not execute until you reinstall the dispatcher."
echo ""
echo "To reinstall: ./install-project-hooks.sh"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
