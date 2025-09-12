#!/bin/bash

mkdir -p tmp

# Clean up any existing test files and swap files
rm -f tmp/test.md ~/.local/state/nvim/swap/*test.md.swp

# Create test file with content that should trigger code actions
echo "I love using VS Code for development" > tmp/test.md

echo "Initial file content:"
cat tmp/test.md

echo -e "\nRunning LSP test with headless Neovim..."

# Run headless with our Lua script (without --clean to use our config)
RUST_LOG=Debug nvim --headless -l scripts/test_code_action.lua

echo -e "\nFinal file content:"
cat tmp/test.md
