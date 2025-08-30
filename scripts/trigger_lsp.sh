#!/bin/bash

mkdir -p tmp

# Clean up any existing test files and swap files
rm -f tmp/test.md ~/.local/state/nvim/swap/*test.md.swp

# Open the test markdown file to trigger LSP and make changes
echo "Initial content" > tmp/test.md
nvim -n tmp/test.md \
  -c "normal! GaMore content" \
  -c "w" \
  -c "sleep 1" \
  -c "normal! Ga and even more" \
  -c "w" \
  -c "sleep 1" \
  -c "quit!" < /dev/null
