# PRD: палитра, emoji-статусы и меню (`wort` 0.2.0)

**Goal** — дополнить `wort` полной палитрой Homebrew, статусными emoji и интерактивным меню.

**Non-goals** — 256/truecolor, произвольные emoji, мультивыбор, вложенные меню, мышь.

**User story** — Как автор CLI на Rust, я хочу фирменные цвета, статусные emoji и готовое меню, чтобы собирать brew-подобные интерфейсы без ручного ANSI.

**Решения**

- Палитра Homebrew: добавить `green`, `magenta`, `cyan`, `default` к `red`, `yellow`, `blue`; enum `Color`, метод `Output::paint`.
- Emoji-статусы: `✔︎` (green), `↑` (green), `⚠` (yellow), `✘` (red), `⊘` (red), `🍺` (бейдж-сводка). Отключение: `Output::no_emoji()`, `WORT_NO_EMOJI`, `--no-emoji`; текстовые fallback-метки; emoji показываются по умолчанию всегда, `NO_COLOR` их не отключает.
- `Output::status`, `Output::status_line` (выравнивание правой подписи по ширине терминала), `Output::summary`.
- Меню: `Menu` (навигация с зацикливанием), `Output::format_menu` (цвет — инверсия `\x1b[7m…\x1b[0m`, без цвета — стрелка `>`), `Output::select` (↑/↓/Enter/Esc/q, только TTY; в не-TTY печатает статичное меню и не блокирует).
- Релиз 0.2.0: VERSION, CHANGELOG, commit, push, тег `v0.2.0`, GitHub release.

**Acceptance criteria**

1. `Color::{Red, Green, Yellow, Blue, Magenta, Cyan, Default}` и `Output::paint`; ANSI-коды 31–36 и 39, в plain-режиме ANSI нет; тесты.
2. Emoji-статусы и `🍺`-сводка; вывод с цветом, без цвета и без emoji покрыт тестами.
3. `no_emoji` работает через API, `WORT_NO_EMOJI` и `--no-emoji`; флаг выше env; `NO_COLOR` emoji не отключает.
4. `status_line` выравнивает правую подпись по переданной/терминальной ширине; в не-TTY компактный вид без ANSI.
5. `format_menu` инвертирует выбранный пункт в цвете и ставит `>` в plain; пустой список и невалидный индекс не паникуют.
6. `Menu::next`/`previous` зациклены и покрыты unit-тестами.
7. `Output::select`: ↑/↓, Enter, Esc/q; скрытие/восстановление курсора; в не-TTY статичное меню и `None` без чтения.
8. `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo doc --no-deps` проходят.
9. README, AGENTS.md, TODO.md, CHANGELOG.md обновлены; версия 0.2.0.

**Open questions** — нет (подтверждено).

**Sources and assumptions** — Homebrew 7.0.21 (`utils/tty.rb`, `utils/formatter.rb`, `utils/output.rb`, `formula_installer.rb`, `download_queue.rb`, `env_config.rb`), `console 0.16.8` (`Style::reverse`, `Term::read_key`, `Key`), текущий `wort/src/output.rs`.

**Risks** — интерактивный ввод не тестируется в unit-тестах (навигация тестируется отдельно, TTY проверяется вручную); скрытый курсор при ошибке — guard; не-TTY не должен блокироваться.
