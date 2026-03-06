# todo-audit

Track and audit TODO comments across your codebase.

`todo-audit` scans your project for TODO, FIXME, HACK, and other comment tags, with optional git blame integration to surface stale items and filter by author.

## Installation

```bash
cargo install todo-audit
```

Or build from source:

```bash
git clone <repo-url>
cd todo-audit
cargo build --release
# Binary is at target/release/todo-audit
```

## Quick Start

```bash
# Scan the current directory
todo-audit

# Scan a specific path
todo-audit src/

# Filter by tag type
todo-audit --type fixme

# Filter by file path
todo-audit --file handlers

# Show only your TODOs (uses git config user.name)
todo-audit --mine

# Show TODOs by a specific author
todo-audit --author "Jane"

# Find stale TODOs older than 90 days
todo-audit --stale 90

# Output as JSON
todo-audit --format json

# Disable colors (for piping)
todo-audit --plain
```

## Example Output

### Text (default)

```
5 TODOs found

  TODO src/auth/login.rs:41
    Validate token expiry before refresh

  FIXME src/api/handlers.rs:87 (jake, 124 days ago)
    Rate limiting not enforced on retry path

  HACK src/api/handlers.rs:315
    Workaround for upstream bug in serde v1.0.152

  BUG src/db/migrate.rs:14
    Migration rollback silently drops data

  OPTIMIZE lib/cache.rs:22
    Eviction policy needs LRU, not FIFO
```

### JSON (`--format json`)

```json
{
  "total": 2,
  "todos": [
    {
      "file": "src/auth/login.rs",
      "line": 41,
      "tag": "TODO",
      "message": "Validate token expiry before refresh"
    },
    {
      "file": "src/api/handlers.rs",
      "line": 87,
      "tag": "FIXME",
      "message": "Rate limiting not enforced on retry path",
      "blame": {
        "author": "jake",
        "date": "2025-11-03",
        "days_ago": 124
      }
    }
  ]
}
```

## Supported Tags

| Tag | Color | Typical Use |
|---|---|---|
| `TODO` | Blue | General task to be done |
| `FIXME` | Red | Broken code that needs fixing |
| `BUG` | Red | Known bug |
| `SAFETY` | Red | Safety-critical concern |
| `HACK` | Yellow | Workaround that should be cleaned up |
| `XXX` | Yellow | Dangerous or fragile code |
| `OPTIMIZE` | Cyan | Performance improvement needed |
| `NOTE` | Cyan | Important context for future readers |

Tags are matched case-insensitively. `todo:`, `TODO:`, `Todo` all match.

## Git Blame Integration

Blame data (author, date, age) is fetched **lazily** -- only when you use a flag that needs it:

- `--stale <DAYS>` -- requires blame to determine age
- `--mine` -- requires blame to match against `git config user.name`
- `--author <NAME>` -- requires blame to match author (case-insensitive substring match)

When none of these flags are used, no git commands are executed, keeping scans fast.

## Flags Reference

| Flag | Value | Description |
|---|---|---|
| `--stale` | `<DAYS>` | Show TODOs older than N days |
| `--mine` | | Show only your TODOs (via git user.name) |
| `--type` | `<TAG>` | Filter by tag (e.g., `fixme`, `hack`) |
| `--author` | `<NAME>` | Filter by git blame author |
| `--format` | `text` / `json` | Output format (default: `text`) |
| `--file` | `<GLOB>` | Filter by file path substring |
| `--plain` | | Disable colored output |

## CI Usage

`todo-audit` exits with code **0** regardless of the number of TODOs found. Combine with standard Unix tools to create CI gates:

```bash
# Fail CI if any FIXMEs exist
if [ "$(todo-audit --type fixme --format json | jq '.total')" -gt 0 ]; then
  echo "FIXMEs found -- please resolve before merging"
  exit 1
fi

# Fail if any TODOs are older than 180 days
if [ "$(todo-audit --stale 180 --format json | jq '.total')" -gt 0 ]; then
  echo "Stale TODOs found (>180 days)"
  exit 1
fi
```

## How It Works

1. Walks the file tree using the `ignore` crate (respects `.gitignore` automatically)
2. Scans each file line-by-line with a regex matching the supported tags
3. Optionally runs `git blame --porcelain` per-line to attach author/date metadata
4. Filters and formats the results

## License

MIT
