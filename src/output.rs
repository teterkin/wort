use std::ffi::OsStr;
use std::io::{self, Write};
use std::time::Duration;

use console::Style;
use indicatif::{ProgressBar, ProgressStyle};

/// Настройки и методы форматированного вывода.
///
/// Экземпляр создаётся через [`Output::detect`] (автоопределение), [`Output::plain`]
/// (принудительный plain-text) или [`Output::detect`] с последующим
/// [`Output::no_color`] для флага `--no-color`.
///
/// ```
/// use wort::Output;
///
/// let out = Output::plain();
/// assert_eq!(out.format_heading("Шаг"), "==> Шаг");
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Output {
    color_stdout: bool,
    color_stderr: bool,
    live: bool,
}

/// Спиннер, созданный через [`Output::spinner`].
///
/// При не-TTY полностью скрыт; методы остаются безопасными no-op.
pub struct Spinner {
    bar: ProgressBar,
}

/// Прогресс-бар, созданный через [`Output::progress`].
///
/// При не-TTY полностью скрыт; методы остаются безопасными no-op.
pub struct Progress {
    bar: ProgressBar,
}

impl Output {
    /// Режим без цвета и без анимации.
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let out = Output::plain();
    /// assert_eq!(out.bold("текст"), "текст");
    /// ```
    pub fn plain() -> Self {
        Self {
            color_stdout: false,
            color_stderr: false,
            live: false,
        }
    }

    /// Определяет режим по TTY и переменной `NO_COLOR`.
    ///
    /// Цвет для stdout и stderr определяется отдельно: нужен TTY на
    /// соответствующем потоке и отсутствие непустого `NO_COLOR`.
    /// Живые анимации доступны только при TTY на stderr.
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let out = Output::detect();
    /// let _ = out.format_heading("Сбор данных");
    /// ```
    pub fn detect() -> Self {
        detect_from(
            console::Term::stdout().is_term(),
            console::Term::stderr().is_term(),
            std::env::var_os("NO_COLOR").as_deref(),
        )
    }

    /// Форматирует заголовок этапа: синий `==>` и жирный заголовок через пробел.
    ///
    /// В plain-режиме возвращает `==> <title>` без ANSI-последовательностей.
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let out = Output::plain();
    /// assert_eq!(out.format_heading("Загрузка"), "==> Загрузка");
    /// ```
    pub fn format_heading(&self, title: &str) -> String {
        format!(
            "{} {}",
            styled("==>", Style::new().blue(), self.color_stdout),
            styled(title, Style::new().bold(), self.color_stdout)
        )
    }

    /// Форматирует предупреждение: жёлтый `Warning:` и сообщение без стиля.
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let out = Output::plain();
    /// assert_eq!(out.format_warning("Мало места"), "Warning: Мало места");
    /// ```
    pub fn format_warning(&self, message: &str) -> String {
        format!(
            "{} {message}",
            styled("Warning:", Style::new().yellow(), self.color_stderr)
        )
    }

    /// Форматирует ошибку: красный `Error:` и сообщение без стиля.
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let out = Output::plain();
    /// assert_eq!(out.format_error("Сбой"), "Error: Сбой");
    /// ```
    pub fn format_error(&self, message: &str) -> String {
        format!(
            "{} {message}",
            styled("Error:", Style::new().red(), self.color_stderr)
        )
    }

    /// Делает текст жирным при включённом цвете stdout.
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let out = Output::plain();
    /// assert_eq!(out.bold("важно"), "важно");
    /// ```
    pub fn bold(&self, text: &str) -> String {
        styled(text, Style::new().bold(), self.color_stdout)
    }

    /// Создаёт спиннер с сообщением.
    ///
    /// В TTY анимация идёт на stderr; при не-TTY спиннер скрыт.
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let out = Output::plain();
    /// let spinner = out.spinner("Сбор данных");
    /// spinner.set_message("Почти готово");
    /// spinner.finish_with_message("Готово");
    /// ```
    pub fn spinner(&self, message: &str) -> Spinner {
        let bar = if self.live {
            let bar = ProgressBar::new_spinner();
            bar.set_style(ProgressStyle::with_template("{spinner} {msg}").unwrap());
            bar.set_message(message.to_owned());
            bar.enable_steady_tick(Duration::from_millis(100));
            bar
        } else {
            ProgressBar::hidden()
        };
        Spinner { bar }
    }

    /// Создаёт прогресс-бар на `len` шагов.
    ///
    /// В TTY рисуется на stderr; при не-TTY скрыт.
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let out = Output::plain();
    /// let progress = out.progress(2);
    /// progress.set_message("Шаг");
    /// progress.inc(1);
    /// progress.finish();
    /// ```
    pub fn progress(&self, len: u64) -> Progress {
        let bar = if self.live {
            let bar = ProgressBar::new(len);
            bar.set_style(ProgressStyle::with_template("{bar:40} {pos}/{len} {msg}").unwrap());
            bar
        } else {
            ProgressBar::hidden()
        };
        Progress { bar }
    }

    /// Печатает заголовок этапа в stdout с переводом строки.
    ///
    /// ```
    /// # use wort::Output;
    /// # let out = Output::plain();
    /// out.heading("Загрузка");
    /// ```
    pub fn heading(&self, title: &str) {
        let mut stdout = io::stdout().lock();
        let _ = self.write_heading(&mut stdout, title);
    }

    /// Печатает предупреждение в stderr с переводом строки.
    ///
    /// ```
    /// # use wort::Output;
    /// # let out = Output::plain();
    /// out.warning("Мало места");
    /// ```
    pub fn warning(&self, message: &str) {
        let mut stderr = io::stderr().lock();
        let _ = self.write_warning(&mut stderr, message);
    }

    /// Печатает ошибку в stderr с переводом строки.
    ///
    /// ```
    /// # use wort::Output;
    /// # let out = Output::plain();
    /// out.error("Сбой");
    /// ```
    pub fn error(&self, message: &str) {
        let mut stderr = io::stderr().lock();
        let _ = self.write_error(&mut stderr, message);
    }

    fn write_heading(&self, writer: &mut impl Write, title: &str) -> io::Result<()> {
        writeln!(writer, "{}", self.format_heading(title))
    }

    fn write_warning(&self, writer: &mut impl Write, message: &str) -> io::Result<()> {
        writeln!(writer, "{}", self.format_warning(message))
    }

    fn write_error(&self, writer: &mut impl Write, message: &str) -> io::Result<()> {
        writeln!(writer, "{}", self.format_error(message))
    }

    /// Принудительно отключает цвет во всех потоках.
    ///
    /// Используйте для флага `--no-color`; приоритет выше `NO_COLOR` и TTY.
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let out = Output::detect().no_color();
    /// assert_eq!(out.format_heading("Шаг"), "==> Шаг");
    /// ```
    pub fn no_color(mut self) -> Self {
        self.color_stdout = false;
        self.color_stderr = false;
        self
    }

    #[cfg(test)]
    fn for_test(color_stdout: bool, color_stderr: bool, live: bool) -> Self {
        Self {
            color_stdout,
            color_stderr,
            live,
        }
    }
}

impl Spinner {
    /// Обновляет текст спиннера.
    pub fn set_message(&self, message: &str) {
        self.bar.set_message(message.to_owned());
    }

    /// Завершает спиннер.
    pub fn finish(self) {
        self.bar.finish();
    }

    /// Завершает спиннер с итоговым сообщением.
    pub fn finish_with_message(self, message: &str) {
        self.bar.finish_with_message(message.to_owned());
    }
}

impl Progress {
    /// Задаёт сообщение прогресс-бара.
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let progress = Output::plain().progress(1);
    /// progress.set_message("Сбор");
    /// progress.finish();
    /// ```
    pub fn set_message(&self, message: &str) {
        self.bar.set_message(message.to_owned());
    }

    /// Устанавливает текущую позицию.
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let progress = Output::plain().progress(2);
    /// progress.set_position(1);
    /// progress.finish();
    /// ```
    pub fn set_position(&self, pos: u64) {
        self.bar.set_position(pos);
    }

    /// Увеличивает текущую позицию на `delta`.
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let progress = Output::plain().progress(1);
    /// progress.inc(1);
    /// progress.finish();
    /// ```
    pub fn inc(&self, delta: u64) {
        self.bar.inc(delta);
    }

    /// Завершает прогресс-бар.
    pub fn finish(self) {
        self.bar.finish();
    }
}

fn resolve_color(is_term: bool, no_color: bool) -> bool {
    is_term && !no_color
}

fn detect_from(stdout_is_term: bool, stderr_is_term: bool, env: Option<&OsStr>) -> Output {
    let no_color = no_color_requested(env);
    Output {
        color_stdout: resolve_color(stdout_is_term, no_color),
        color_stderr: resolve_color(stderr_is_term, no_color),
        live: stderr_is_term,
    }
}

fn no_color_requested(value: Option<&OsStr>) -> bool {
    value.is_some_and(|v| !v.is_empty())
}

fn styled(text: &str, style: Style, enabled: bool) -> String {
    style.force_styling(enabled).apply_to(text).to_string()
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    #[test]
    fn plain_rendering_matches_brew() {
        let out = Output::plain();
        assert_eq!(out.format_heading("Downloading"), "==> Downloading");
        assert_eq!(out.format_warning("low disk"), "Warning: low disk");
        assert_eq!(out.format_error("boom"), "Error: boom");
        assert_eq!(out.bold("important"), "important");
    }

    #[test]
    fn styled_rendering_matches_brew() {
        let out = Output::for_test(true, true, false);
        assert_eq!(
            out.format_heading("Downloading"),
            "\x1b[34m==>\x1b[0m \x1b[1mDownloading\x1b[0m"
        );
        assert_eq!(
            out.format_warning("low disk"),
            "\x1b[33mWarning:\x1b[0m low disk"
        );
        assert_eq!(out.format_error("boom"), "\x1b[31mError:\x1b[0m boom");
        assert_eq!(out.bold("important"), "\x1b[1mimportant\x1b[0m");
    }

    #[test]
    fn writes_heading_to_stdout_and_messages_to_stderr() {
        let out = Output::for_test(true, true, false);
        let mut stdout = Vec::new();
        out.write_heading(&mut stdout, "Step").unwrap();
        assert_eq!(
            String::from_utf8(stdout).unwrap(),
            "\x1b[34m==>\x1b[0m \x1b[1mStep\x1b[0m\n"
        );
        let mut stderr = Vec::new();
        out.write_warning(&mut stderr, "careful").unwrap();
        out.write_error(&mut stderr, "boom").unwrap();
        assert_eq!(
            String::from_utf8(stderr).unwrap(),
            "\x1b[33mWarning:\x1b[0m careful\n\x1b[31mError:\x1b[0m boom\n"
        );
    }

    #[test]
    fn no_color_flag_disables_colors_even_on_tty() {
        let out = Output::for_test(true, true, false).no_color();
        assert_eq!(out.format_heading("Step"), "==> Step");
        assert_eq!(out.format_warning("careful"), "Warning: careful");
        assert_eq!(out.format_error("boom"), "Error: boom");
    }

    #[test]
    fn color_decision_follows_flag_env_tty_precedence() {
        assert!(resolve_color(true, false));
        assert!(!resolve_color(false, false));
        assert!(!resolve_color(true, true));
        assert!(no_color_requested(Some(OsStr::new("1"))));
        assert!(no_color_requested(Some(OsStr::new("anything"))));
        assert!(!no_color_requested(Some(OsStr::new(""))));
        assert!(!no_color_requested(None));
    }

    #[test]
    fn detect_from_applies_env_and_per_stream_tty() {
        let tty = detect_from(true, true, None);
        assert_eq!(
            tty.format_heading("Step"),
            "\x1b[34m==>\x1b[0m \x1b[1mStep\x1b[0m"
        );
        let env_no_color = detect_from(true, true, Some(OsStr::new("1")));
        assert_eq!(env_no_color.format_heading("Step"), "==> Step");
        let empty_env = detect_from(true, true, Some(OsStr::new("")));
        assert_eq!(
            empty_env.format_heading("Step"),
            "\x1b[34m==>\x1b[0m \x1b[1mStep\x1b[0m"
        );
        let mixed = detect_from(true, false, None);
        assert_eq!(
            mixed.format_heading("Step"),
            "\x1b[34m==>\x1b[0m \x1b[1mStep\x1b[0m"
        );
        assert_eq!(mixed.format_warning("careful"), "Warning: careful");
        let not_tty = detect_from(false, false, None);
        assert_eq!(not_tty.format_heading("Step"), "==> Step");
    }

    #[test]
    fn spinner_and_progress_are_hidden_when_not_live() {
        assert!(!Output::plain().live);
        assert!(detect_from(true, true, None).live);
        assert!(detect_from(false, true, None).live);
        assert!(!detect_from(true, false, None).live);

        let out = Output::plain();
        let spinner = out.spinner("Collecting");
        assert!(spinner.bar.is_hidden());
        spinner.set_message("Still collecting");
        spinner.finish_with_message("Done");

        let progress = out.progress(5);
        assert!(progress.bar.is_hidden());
        progress.inc(1);
        progress.set_position(2);
        progress.finish();
    }
}
