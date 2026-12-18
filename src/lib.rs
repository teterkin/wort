//! # wort
//!
//! Лёгкая библиотека терминального вывода в эстетике Homebrew.
//! Построена на крейтах [`console`] и [`indicatif`].
//!
//! ## Быстрый старт
//!
//! ```no_run
//! use wort::{Output, Status};
//!
//! let out = Output::detect();
//! out.heading("Загрузка");
//! out.warning("Мало места на диске");
//! out.error("Не удалось скачать файл");
//! let line = out.status(Status::Success, "готово");
//! let badge = out.summary("/opt/homebrew/Cellar/x");
//! # let _ = (line, badge);
//! ```
//!
//! ## Цвет, emoji и деградация
//!
//! [`Output::detect`] включает цвет только для TTY-потока и только если
//! переменная `NO_COLOR` пуста или не задана. Флаг `--no-color` приложения
//! передаётся вызовом [`Output::no_color`] и имеет наивысший приоритет.
//! Emoji включены по умолчанию и отключаются непустой `WORT_NO_EMOJI` или
//! [`Output::no_emoji`]; при отключении используются текстовые метки.
//! Спиннер и прогресс-бар рисуются только при TTY на stderr; иначе они
//! полностью скрыты, а текст остаётся в plain-виде.
//!
//! ## Палитра и палитра статусов
//!
//! ```
//! use wort::{Color, Output};
//!
//! let out = Output::plain();
//! assert_eq!(out.paint("текст", Color::Green), "текст");
//! ```
//!
//! ## Меню
//!
//! ```
//! use wort::{Menu, Output};
//!
//! let mut menu = Menu::new(["Exit", "Run demo again"]);
//! menu.next();
//! assert_eq!(Output::plain().format_menu(&menu), "  Exit\n> Run demo again");
//! ```
//!
//! ```
//! use wort::Output;
//!
//! let out = Output::plain();
//! assert_eq!(out.format_heading("Сбор"), "==> Сбор");
//! assert_eq!(out.format_warning("Нет данных"), "Warning: Нет данных");
//! assert_eq!(out.format_error("Сбой"), "Error: Сбой");
//! ```

pub use output::{Color, Menu, Output, Progress, Spinner, Status};

mod output;
