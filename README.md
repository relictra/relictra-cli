# relictra-cli

[Русская версия](README.ru.md)

A command-line tool that copies [Relictra Architecture](https://github.com/fr1ckss/relictra-architecture) agent rules into the current project.

This is my first project, and the first one I have written in Rust.

## Commands

```sh
relictra-cli install
relictra-cli init --agent <cursor|codex|claude|opencode> [--level <learn|dev>]
relictra-cli update
```

- `install` clones the architecture repository into `~/.relictra/architecture`.
- `init` writes the rules into the current project. Cursor gets `.cursor/rules/`. Codex, Claude, and OpenCode get `AGENTS.md` (Claude also gets a `CLAUDE.md` that points at it). `--level learn` or `--level dev` adds the matching level rules. If the architecture is not installed yet, `init` installs it first.
- `update` runs `git pull` in `~/.relictra/architecture`, so the local rules match the latest architecture. It refreshes those rules only. It does not rebuild this CLI.

## Releases

A new version of the CLI is published with [cargo-dist](https://opensource.axo.dev/cargo-dist/). Pushing a version tag such as `v0.1.1` starts [`.github/workflows/release.yml`](.github/workflows/release.yml). That workflow runs `dist`, which builds the binaries and the shell and PowerShell installers and uploads them to the GitHub Release.

The installers also install an updater, `relictra-cli-update`. Running it downloads a newer release built by the same dist workflow.

To build locally:

```sh
cargo build --release
```

The binary is `target/release/relictra-cli`.

## License

Apache-2.0. See [LICENSE](LICENSE).
