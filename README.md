# wort

Лёгкая библиотека терминального вывода на Rust в эстетике Homebrew.
Построена на `console` и `indicatif`: этапы `==>`, предупреждения и ошибки,
жирный текст, спиннеры и прогресс-бары с автоматической деградацией в plain-text.

## Возможности

- Заголовок этапа: синий `==>` и жирный заголовок (stdout).
- `Warning:` (жёлтый) и `Error:` (красный) в stderr, сообщение без стиля.
- Жирный текст через `Output::bold`.
- Полная палитра Homebrew: red, green, yellow, blue, magenta, cyan, default.
- Emoji-статусы `✔︎`, `↑`, `⚠`, `✘`, `⊘`, сводка `🍺`, `status_line` с правой подписью.
- Меню: инверсия выбранного пункта в цвете или стрелка `>` без цвета,
  интерактивный выбор со стрелками и Enter/Esc/q.
- Спиннер и прогресс-бар на `indicatif`, скрытые при перенаправлении вывода.
- TTY-детекция отдельно для stdout и stderr, поддержка `NO_COLOR`, `WORT_NO_EMOJI`,
  `--no-color` и `--no-emoji`.

## Установка

Локальная зависимость (репозитории лежат рядом):

```toml
[dependencies]
wort = { path = "../wort" }
```

Для внешнего проекта — git-зависимость с точным коммитом:

```toml
[dependencies]
wort = { git = "https://github.com/teterkin/wort.git", rev = "<коммит>" }
```

Версии зависимостей самого `wort` закреплены точно, `Cargo.lock` хранится в репозитории.

## Быстрый старт

```rust
use wort::Output;

fn main() {
    let out = Output::detect();
    out.heading("Загрузка");
    out.warning("Мало места на диске");
    out.error("Файл не найден");

    let bold = out.bold("важно");
    println!("{bold}");

    let spinner = out.spinner("Сбор данных");
    spinner.finish_with_message("Готово");

    let progress = out.progress(3);
    for _ in 0..3 {
        progress.inc(1);
    }
    progress.finish();
}
```

Пример вывода без цвета (перенаправление в файл):

```text
==> Загрузка
Warning: Мало места на диске
Error: Файл не найден
важно
```

В TTY с цветом заголовок выглядит как синий `==>` и жирный текст:
`\x1b[34m==>\x1b[0m \x1b[1mЗагрузка\x1b[0m`.

## Цвет и деградация

| Условие | Цвет |
| --- | --- |
| `--no-color` (`Output::no_color`) | выключен всегда |
| непустая `NO_COLOR` | выключен всегда |
| поток не является TTY | выключен для этого потока |
| TTY и нет запретов | включён |

Приоритет: `--no-color` > `NO_COLOR` > TTY. Цвет stdout и stderr
определяется независимо. Спиннер и прогресс-бар рисуются только при TTY
на stderr; при перенаправлении они скрыты. `--no-color` отключает только
цвет, анимации в TTY остаются.

Emoji включены по умолчанию и не зависят от `NO_COLOR`. Отключаются непустой
`WORT_NO_EMOJI` или `Output::no_emoji()` (флаг `--no-emoji` приложения):
вместо символов выводятся метки `(ok)`, `(upgradable)`, `(warning)`,
`(error)`, `(unavailable)`, а бейдж `🍺` опускается.

## Меню

```rust
use wort::{Menu, Output};

let out = Output::plain();
let mut menu = Menu::new(["Exit", "Run demo again"]);
menu.next();
println!("{}", out.format_menu(&menu)); // "  Exit\n> Run demo again"

let choice = out.select(&["Exit", "Run demo again"], 0)?; // в TTY: ↑/↓, Enter, Esc/q
```

В цветном режиме выбранный пункт инвертируется (`\x1b[7m…\x1b[0m`), без цвета
(включая `--no-color`/`NO_COLOR`/не-TTY) получает префикс `> `.
В не-TTY `select` печатает статичное меню и сразу возвращает `None`.

## Архитектура

- `src/lib.rs` — документация крейта и реэкспорт публичного API.
- `src/output.rs` — вся логика:
  - `Output` хранит флаги цвета для stdout/stderr, emoji и признак живого TTY;
  - `Output::detect` читает TTY-потоки, `NO_COLOR` и `WORT_NO_EMOJI`;
  - форматирование идёт через `console::Style::force_styling`, поэтому
    включение цвета не зависит от глобальных настроек `console`;
  - `Color`, `Status`, `Menu` — палитра, статусы и состояние меню;
  - `Output::select` использует `console::Term::read_key`, скрывает курсор
    и восстанавливает его через guard;
  - `Spinner` и `Progress` — тонкие обёртки над `indicatif::ProgressBar`,
    которые при не-TTY создают скрытый бар.

Поток данных: `Output::detect` → флаги → `format_*`/`write_*` для текста или
`spinner`/`progress` для анимаций.

## Интеграция в бинарник (на примере `wort_fetch`)

1. Создайте бинарный крейт и подключите библиотеку:

   ```toml
   [dependencies]
   wort = { path = "../wort" }
   clap = { version = "=4.6.10", features = ["derive"] }
   ```

2. Опишите флаг `--no-color` через `clap` и задайте приоритет цвета:

   ```rust
   #[derive(clap::Parser)]
   struct Cli {
       #[arg(long)]
       no_color: bool,
   }

   let cli = Cli::parse();
   let out = Output::detect();
   let out = if cli.no_color { out.no_color() } else { out };
   ```

3. Печатайте этапы и предупреждения:

   ```rust
   out.heading("Сбор системной информации");
   out.warning("Переменная SHELL не задана");
   ```

4. Показывайте процесс сбора через спиннер и прогресс-бар:

   ```rust
   let spinner = out.spinner("Опрос системы");
   // сбор метрик
   spinner.finish();

   let progress = out.progress(metrics.len() as u64);
   for _ in &metrics {
       progress.inc(1);
   }
   progress.finish();
   ```

5. Оформляйте итоговые поля жирным текстом:

   ```rust
   println!("{} {}", out.bold("Chip"), chip);
   ```

6. Проверьте деградацию:

   ```sh
   cargo run --quiet | cat -v              # без ANSI
   NO_COLOR=1 cargo run --quiet | cat -v   # без ANSI
   cargo run --quiet -- --no-color | cat -v # без ANSI
   ```

## Версии и релизы

Текущая версия — `0.2.0` (`VERSION`, `CHANGELOG.md`, тег `v0.2.0`).
Проект следует Semantic Versioning; релизы описаны в `CHANGELOG.md`.

## Лицензия

MIT, см. `LICENSE`.
