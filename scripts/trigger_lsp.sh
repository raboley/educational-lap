#!/bin/bash
# Open the test markdown file to trigger LSP
nvim test.md -c "sleep 2" -c "quit!" < /dev/null