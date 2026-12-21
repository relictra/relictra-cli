# relictra-cli

[English](README.md)

Утилита командной строки, которая копирует правила агентов [Relictra Architecture](https://github.com/fr1ckss/relictra-architecture) в текущий проект.

Это мой первый проект вообще и первый проект на Rust.

## Команды

```sh
relictra-cli install
relictra-cli init --agent <cursor|codex|claude|opencode> [--level <learn|dev>]
relictra-cli update
```

- `install` клонирует репозиторий архитектуры в `~/.relictra/architecture`.
- `init` записывает правила в текущий проект. Для Cursor это `.cursor/rules/`. Для Codex, Claude и OpenCode — `AGENTS.md` (для Claude ещё создаётся `CLAUDE.md` со ссылкой на него). `--level learn` или `--level dev` добавляет правила соответствующего уровня. Если архитектура ещё не установлена, `init` ставит её сам.
- `update` выполняет `git pull` в `~/.relictra/architecture`, чтобы локальные правила совпали с последней версией архитектуры. Команда обновляет только эти правила и не пересобирает сам CLI.

## Релизы

Новая версия CLI публикуется через [cargo-dist](https://opensource.axo.dev/cargo-dist/). Пуш тега версии, например `v0.1.1`, запускает [`.github/workflows/release.yml`](.github/workflows/release.yml). В этом workflow работает `dist`: он собирает бинарники и установщики для shell и PowerShell и загружает их в GitHub Release.

Установщики также ставят программу обновления `relictra-cli-update`. Она скачивает более новый релиз, собранный тем же workflow dist.

Локальная сборка:

```sh
cargo build --release
```

Бинарник лежит в `target/release/relictra-cli`.

## Лицензия

Apache-2.0. См. [LICENSE](LICENSE).
