#!/bin/bash
# Test script for terminal detection
# Run ClaudeHooker and watch for terminal changes

echo "Starting ClaudeHooker..."
echo "Instructions:"
echo "1. Switch between ClaudeHooker and Warp windows"
echo "2. Switch between different Warp windows with different directories"
echo "3. Watch the logs below for 'Terminal changed' messages"
echo ""
echo "Press Ctrl+C to stop"
echo ""

cargo run 2>&1 | grep --line-buffered -E "(Terminal changed|Working dir)"
