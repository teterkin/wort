# wort

Лёгкая библиотека терминального вывода на Rust в эстетике Homebrew.
Построена на `console` и `indicatif`: этапы `==>`, предупреждения и ошибки,
жирный текст, спиннеры и прогресс-бары с автоматической деградацией в plain-text.

## Возможности

- Заголовок этапа: синий `==>` и жирный заголовок (stdout).
- `Warning:` (жёлтый) и `Error:` (красный) в stderr, сообщение без стиля.
- Жирный текст через `Output::bold`.
- Спиннер и прогресс-бар на `indicatif`, скрытые при перенаправлении вывода.
- TTY-детекция отдельно для stdout и stderr, поддержка `NO_COLOR` и `--no-color`.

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

## Архитектура

- `src/lib.rs` — документация крейта и реэкспорт публичного API.
- `src/output.rs` — вся логика:
  - `Output` хранит флаги цвета для stdout/stderr и признак живого TTY;
  - `Output::detect` читает `Term::stdout().is_term()`, `Term::stderr().is_term()` и `NO_COLOR`;
  - форматирование идёт через `console::Style::force_styling`, поэтому
    включение цвета не зависит от глобальных настроек `console`;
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

Текущая версия — `0.1.0` (`VERSION`, `CHANGELOG.md`, тег `v0.1.0`).
Проект следует Semantic Versioning; релизы описаны в `CHANGELOG.md`.

## Лицензия

MIT, см. `LICENSE`.
