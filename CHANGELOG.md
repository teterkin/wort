# Changelog

Все значимые изменения проекта документируются здесь.
Формат основан на Keep a Changelog, версии — на Semantic Versioning.

## [0.2.0] - 2026-12-18

### Added

- Полная палитра Homebrew: `green`, `magenta`, `cyan`, `default` (`Color`, `Output::paint`).
- Emoji-статусы `✔︎`, `↑`, `⚠`, `✘`, `⊘`, бейдж-сводка `🍺`, `Output::status`,
  `Output::status_line`, `Output::summary`.
- Отключение emoji: `Output::no_emoji`, переменная `WORT_NO_EMOJI`, текстовые метки.
- Меню: `Menu`, `Output::format_menu` (инверсия в цвете, `>` без цвета),
  интерактивный `Output::select` (↑/↓, Enter, Esc/q).

## [0.1.0] - 2026-12-18

### Added

- Библиотека терминального вывода `wort` в эстетике Homebrew.
