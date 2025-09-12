#!/bin/bash

mkdir -p tmp

# Clean up any existing test files and swap files
rm -f tmp/test.md ~/.local/state/nvim/swap/*test.md.swp

# Open the test markdown file to trigger LSP and make changes
echo "I love using VS Code for development" > tmp/test.md
nvim -n tmp/test.md \
  -c "normal! gg" \
  -c "sleep 2" \
  -c "lua vim.lsp.buf.code_action()" \
  -c "sleep 2" \
  -c "normal! 1\<CR>" \
  -c "sleep 2" \
  -c "w" \
  -c "quit!" < /dev/null
