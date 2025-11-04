# GitHub Stats Dashboard

A Rust CLI tool that fetches and displays GitHub user statistics in your terminal.

(I made this to learn Rust, specifically API's and arg parsing)

## What it does

Shows GitHub stats for any user:
- Total stars and forks across repos
- Top programming languages with percentages
- Recent activity feed
- User profile info (bio, followers, etc.)
- Contribution streak and commit counts
- ASCII contribution graph

## Usage

```bash
github-stats <username>
```

## Building

```bash
cargo build --release
```

The binary will be in `target/release/github-stats`.

## Requirements

- Rust 1.70 or higher
- Internet connection (hits GitHub API)

## How it works

Fetches data from GitHub's public REST API and formats it for terminal display. No authentication needed for basic stats.

## Rate limits

GitHub allows 60 requests/hour for unauthenticated requests. The tool will show a warning if you hit the limit.
