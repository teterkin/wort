//! # wort
//!
//! Лёгкая библиотека терминального вывода в эстетике Homebrew.
//! Построена на крейтах [`console`] и [`indicatif`].
//!
//! ## Быстрый старт
//!
//! ```no_run
//! use wort::Output;
//!
//! let out = Output::detect();
//! out.heading("Загрузка");
//! out.warning("Мало места на диске");
//! out.error("Не удалось скачать файл");
//! let bold = out.bold("важно");
//! let _ = bold;
//! ```
//!
//! ## Цвет и деградация
//!
//! [`Output::detect`] включает цвет только для TTY-потока и только если
//! переменная `NO_COLOR` пуста или не задана. Флаг `--no-color` приложения
//! передаётся вызовом [`Output::no_color`] и имеет наивысший приоритет.
//! Спиннер и прогресс-бар рисуются только при TTY на stderr; иначе они
//! полностью скрыты, а текст остаётся в plain-виде.
//!
//! ```
//! use wort::Output;
//!
//! let out = Output::plain();
//! assert_eq!(out.format_heading("Сбор"), "==> Сбор");
//! assert_eq!(out.format_warning("Нет данных"), "Warning: Нет данных");
//! assert_eq!(out.format_error("Сбой"), "Error: Сбой");
//! ```

pub use output::{Output, Progress, Spinner};

mod output;
