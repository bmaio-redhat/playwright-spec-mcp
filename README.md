# playwright-spec-mcp

A Rust MCP server that surfaces Playwright TypeScript test suites as structured markdown for AI agents — using STD (Software Test Description) documents as the primary source, with spec file metadata as a secondary layer.

## What it does

- **STD-first**: serves human-authored `docs/*.md` test description documents directly
- **Spec metadata**: parses `*.spec.ts` files to extract test names, Jira IDs (`ID(CNV-XXXXX)`), tags, and skip status, appended as a reference table below each STD
- **Search**: finds tests by Jira ID, keyword, or tag — returns the matching STD section as context
- Never writes to disk or git

## Tools

| Tool | Description |
|------|-------------|
| `list_std_docs` | List all STD documents, optionally filtered by tier/feature |
| `get_std_doc` | Get a STD doc by relative path, with spec metadata appended |
| `get_all_specs_markdown` | All STDs for a tier/feature in one document |
| `list_spec_files` | List spec files with `✅ STD` / `⚠ no STD` coverage badges |
| `get_spec_markdown` | STD for a specific spec file (falls back to spec metadata) |
| `search_tests` | Search by Jira ID, name keyword, or tag — includes STD excerpt |

## Build

```bash
cargo build --release
```

The binary is produced at `target/release/playwright-spec-mcp`.

## Cursor MCP config

Add to `~/.cursor/mcp.json`, replacing the paths with your own:

```json
{
  "mcpServers": {
    "playwright-spec-mcp": {
      "command": "/path/to/playwright-spec-mcp/target/release/playwright-spec-mcp",
      "env": {
        "PLAYWRIGHT_TESTS_ROOT": "/path/to/your/playwright/tests",
        "PLAYWRIGHT_DOCS_ROOT": "/path/to/your/playwright/docs",
        "SPEC_MCP_LOG": "warn"
      }
    }
  }
}
```

- `PLAYWRIGHT_TESTS_ROOT` — absolute path to your `tests/` directory containing `*.spec.ts` files
- `PLAYWRIGHT_DOCS_ROOT` — absolute path to your `docs/` directory containing STD markdown files
- `SPEC_MCP_LOG` — log level sent to stderr (`warn`, `info`, `debug`)

Both roots can also be passed per-call as `root` / `docs_root` parameters if you prefer not to set env vars.

## STD document format

STD docs live under `docs/` mirroring the `tests/` tree:

```
playwright/
├── tests/
│   ├── tier1/checkups/checkups.spec.ts
│   └── tier1/virtualmachines/vm-actions/vm-lifecycle-actions.spec.ts
└── docs/
    ├── tier1/checkups.md          ← STD for checkups spec
    └── tier1/virtualmachines/vm-actions.md  ← STD for all vm-action specs
```

The server resolves the best-matching doc by walking up the path tree and trying progressively shorter feature names (e.g. `vm-lifecycle-actions` → `vm-actions` → `vm`).

## Running tests

```bash
cargo test
```

Unit tests use in-memory fixtures. Integration tests run against the real project if the configured paths exist, and are silently skipped otherwise.

## Logging

Set `SPEC_MCP_LOG=debug` for verbose output to stderr.
