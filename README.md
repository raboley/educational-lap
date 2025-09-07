# Educational LSP

A simple Language Server Protocol (LSP) implementation in Rust for educational purposes.

## Features

- LSP message parsing and handling
- JSON-RPC 2.0 protocol support
- Logging to `app.log` for debugging
- Hot reload development workflow

## Development Setup

### Prerequisites

- Rust (latest stable)
- Neovim
- Task (taskfile.dev)
- cargo-watch (`cargo install cargo-watch`)

### Neovim Configuration

The project includes a minimal Neovim configuration that automatically loads the LSP. Create or update your `~/.config/nvim/init.lua`:

```lua
-- Simple init.lua for educational LSP testing

-- Start the LSP client
local client = vim.lsp.start_client({
    name = "educationallsp",
    cmd = { "/Users/russellboley/git/educationallsp/target/debug/educationallsp" },
    root_dir = vim.fn.getcwd(),
})

if not client then
    vim.notify("Failed to start educationallsp")
    return
end

-- Set up LSP key mappings
local function setup_lsp_keymaps(bufnr)
    local opts = { noremap = true, silent = true, buffer = bufnr }
    vim.keymap.set('n', 'gd', vim.lsp.buf.definition, opts)
    vim.keymap.set('n', 'K', vim.lsp.buf.hover, opts)
    vim.keymap.set('n', 'gr', vim.lsp.buf.references, opts)
    vim.keymap.set('n', '<leader>rn', vim.lsp.buf.rename, opts)
end

-- Attach to markdown files
vim.api.nvim_create_autocmd("FileType", {
    pattern = "markdown",
    callback = function()
        local bufnr = vim.api.nvim_get_current_buf()
        vim.lsp.buf_attach_client(bufnr, client)
        setup_lsp_keymaps(bufnr)
    end,
})

-- Also attach immediately if opening a markdown file
if vim.bo.filetype == "markdown" then
    local bufnr = vim.api.nvim_get_current_buf()
    vim.lsp.buf_attach_client(bufnr, client)
    setup_lsp_keymaps(bufnr)
end
```

**Important**: Update the path in the `cmd` field to match your project location.

### Development Workflow

1. **Build and run the development loop**:
   ```bash
   task watch
   ```

2. **Run with debug logging**:
   ```bash
   RUST_LOG=debug task watch
   ```

3. **Available log levels**:
   - `RUST_LOG=error` - Only errors
   - `RUST_LOG=warn` - Warnings and above
   - `RUST_LOG=info` - Info and above (default)
   - `RUST_LOG=debug` - Debug and above (recommended for development)
   - `RUST_LOG=trace` - All logging

4. **What happens during `task watch`**:
   - Cargo builds the project
   - Runs all tests
   - Opens Neovim with `test.md` to trigger the LSP
   - Closes Neovim automatically after 2 seconds
   - Repeats when files change

5. **Monitor LSP activity**:
   ```bash
   tail -f app.log
   ```

The `app.log` file will show LSP initialization messages and protocol communication. Use debug logging to see detailed message parsing and buffer operations.

### Files

- `src/main.rs` - Entry point and stdin message loop
- `src/rpc.rs` - LSP message parsing and protocol handling
- `src/lsp/` - LSP-specific message structures
- `test.md` - Test file used to trigger the LSP during development
- `scripts/trigger_lsp.sh` - Script to open/close Neovim for testing
- `app.log` - Runtime log output from the LSP server

### Validation

A successful development loop should show:
1. Build and test output in the terminal
2. Neovim opening and closing automatically
3. Fresh log entries in `app.log` with LSP initialization messages

Example log output (INFO level):
```
17:09:38 [INFO] Starting Educational LSP
17:09:38 [INFO] recieved method: initialize
17:09:38 [INFO] go initialize request: InitializeRequest { ... }
```

Example log output with `RUST_LOG=debug`:
```
17:09:38 [INFO] Starting Educational LSP
17:09:38 [DEBUG] Log level set to: Debug
17:09:38 [DEBUG] Read 87 bytes from stdin
17:09:38 [DEBUG] Found complete message of 87 bytes
17:09:38 [DEBUG] Successfully decoded message with method: initialize
17:09:38 [INFO] recieved method: initialize
17:09:38 [INFO] go initialize request: InitializeRequest { ... }
```
