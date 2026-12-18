use std::ffi::OsStr;
use std::io::{self, Write};
use std::time::Duration;

use console::{Key, Style, Term};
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
/// Цвета палитры Homebrew: ANSI-коды 31–36 и 39 (`Default`).
///
/// ```
/// use wort::{Color, Output};
///
/// let out = Output::plain();
/// assert_eq!(out.paint("текст", Color::Cyan), "текст");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    Default,
}

/// Статус операции в стиле Homebrew.
///
/// В режиме с emoji выводится символ (`✔︎`, `↑`, `⚠`, `✘`, `⊘`) цвета статуса;
/// без emoji — текстовая метка (`(ok)`, `(upgradable)`, `(warning)`, `(error)`,
/// `(unavailable)`).
///
/// ```
/// use wort::{Output, Status};
///
/// let out = Output::plain();
/// assert_eq!(out.status(Status::Success, "готово"), "✔︎ готово");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Success,
    Upgradable,
    Warning,
    Error,
    Unavailable,
}

/// Состояние меню: пункты и индекс выбранного.
///
/// ```
/// use wort::Menu;
///
/// let mut menu = Menu::new(["Exit", "Run demo again"]);
/// menu.next();
/// assert_eq!(menu.selected(), 1);
/// menu.next();
/// assert_eq!(menu.selected(), 0);
/// ```
#[derive(Debug, Clone)]
pub struct Menu {
    items: Vec<String>,
    selected: usize,
}

impl Menu {
    /// Создаёт меню; выбран первый пункт (или 0 для пустого меню).
    pub fn new<I, S>(items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            items: items.into_iter().map(Into::into).collect(),
            selected: 0,
        }
    }

    /// Возвращает количество пунктов.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Проверяет, пусто ли меню.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Возвращает индекс выбранного пункта.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Переводит выбор на следующий пункт с зацикливанием.
    pub fn next(&mut self) {
        if !self.items.is_empty() {
            self.selected = (self.selected + 1) % self.items.len();
        }
    }

    /// Переводит выбор на предыдущий пункт с зацикливанием.
    pub fn previous(&mut self) {
        if !self.items.is_empty() {
            self.selected = (self.selected + self.items.len() - 1) % self.items.len();
        }
    }

    fn set_selected(&mut self, index: usize) {
        if !self.items.is_empty() {
            self.selected = index.min(self.items.len() - 1);
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Output {
    color_stdout: bool,
    color_stderr: bool,
    emoji: bool,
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
    /// Режим без цвета и без анимации. Emoji остаются включёнными;
    /// отключите их через [`Output::no_emoji`].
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
            emoji: true,
            live: false,
        }
    }

    /// Определяет режим по TTY и переменным `NO_COLOR` / `WORT_NO_EMOJI`.
    ///
    /// Цвет для stdout и stderr определяется отдельно: нужен TTY на
    /// соответствующем потоке и отсутствие непустого `NO_COLOR`.
    /// Живые анимации доступны только при TTY на stderr.
    /// Emoji включены по умолчанию и отключаются непустой `WORT_NO_EMOJI`
    /// (или флагом `--no-emoji` через [`Output::no_emoji`]); `NO_COLOR`
    /// на них не влияет.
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
            std::env::var_os("WORT_NO_EMOJI").as_deref(),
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

    /// Принудительно отключает emoji, заменяя их текстовыми метками.
    ///
    /// Используйте для флага `--no-emoji`; приоритет выше `WORT_NO_EMOJI`.
    ///
    /// ```
    /// use wort::{Output, Status};
    ///
    /// let out = Output::plain().no_emoji();
    /// assert_eq!(out.status(Status::Success, "готово"), "готово (ok)");
    /// ```
    pub fn no_emoji(mut self) -> Self {
        self.emoji = false;
        self
    }

    /// Форматирует строку статуса с символом Homebrew или текстовой меткой.
    ///
    /// ```
    /// use wort::{Output, Status};
    ///
    /// let out = Output::plain();
    /// assert_eq!(out.status(Status::Warning, "место"), "⚠ место");
    /// let no_emoji = out.no_emoji();
    /// assert_eq!(no_emoji.status(Status::Warning, "место"), "место (warning)");
    /// ```
    pub fn status(&self, status: Status, message: &str) -> String {
        let color = status_color(status);
        if self.emoji {
            format!("{} {message}", self.paint(status_mark(status), color))
        } else {
            format!("{message} {}", self.paint(status_label(status), color))
        }
    }

    /// Форматирует строку сводки с бейджем `🍺` (без него в режиме `no_emoji`).
    ///
    /// ```
    /// use wort::Output;
    ///
    /// let out = Output::plain();
    /// assert_eq!(out.summary("/opt/homebrew/Cellar/x"), "🍺  /opt/homebrew/Cellar/x");
    /// ```
    pub fn summary(&self, message: &str) -> String {
        if self.emoji {
            format!("🍺  {message}")
        } else {
            message.to_owned()
        }
    }

    /// Форматирует строку статуса с правой подписью по ширине терминала.
    ///
    /// В не-TTY подпись отделяется одним пробелом.
    ///
    /// ```
    /// use wort::{Output, Status};
    ///
    /// let out = Output::plain();
    /// let line = out.status_line_with_width(Status::Success, "Bottle htop", "Verified", 30);
    /// assert!(line.starts_with("✔︎ Bottle htop"));
    /// assert!(line.ends_with("Verified"));
    /// ```
    pub fn status_line(&self, status: Status, message: &str, right: &str) -> String {
        let width = if console::Term::stdout().is_term() {
            console::Term::stdout().size().1 as usize
        } else {
            0
        };
        self.status_line_with_width(status, message, right, width)
    }

    /// То же, что [`Output::status_line`], но с заданной шириной `width`.
    ///
    /// ```
    /// use wort::{Output, Status};
    ///
    /// let out = Output::plain();
    /// assert_eq!(
    ///     out.status_line_with_width(Status::Success, "ok", "done", 5),
    ///     "✔︎ ok done"
    /// );
    /// ```
    pub fn status_line_with_width(
        &self,
        status: Status,
        message: &str,
        right: &str,
        width: usize,
    ) -> String {
        let left = self.status(status, message);
        let left_width = console::measure_text_width(&left);
        let right_width = console::measure_text_width(right);
        if width > left_width + right_width + 1 {
            let padding = width - left_width - right_width;
            format!("{left}{}{right}", " ".repeat(padding))
        } else {
            format!("{left} {right}")
        }
    }

    /// Генерирует текст меню: выбранный пункт инвертирован при цвете
    /// или помечен `>` без цвета.
    ///
    /// ```
    /// use wort::{Menu, Output};
    ///
    /// let menu = Menu::new(["Exit", "Run demo again"]);
    /// let text = Output::plain().format_menu(&menu);
    /// assert_eq!(text, "> Exit\n  Run demo again");
    /// ```
    pub fn format_menu(&self, menu: &Menu) -> String {
        menu.items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let selected = index == menu.selected;
                if self.color_stdout {
                    if selected {
                        styled(item, Style::new().reverse(), true)
                    } else {
                        item.clone()
                    }
                } else if selected {
                    format!("> {item}")
                } else {
                    format!("  {item}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Запускает интерактивное меню в TTY (↑/↓, Enter, Esc/q).
    ///
    /// Возвращает индекс выбранного пункта или `None` при отмене.
    /// В не-TTY печатает статичное меню и сразу возвращает `None`.
    ///
    /// ```no_run
    /// use wort::Output;
    ///
    /// let choice = Output::detect().select(&["Exit", "Run demo again"], 0)?;
    /// # Ok::<(), std::io::Error>(())
    /// ```
    pub fn select<S: AsRef<str>>(&self, items: &[S], default: usize) -> io::Result<Option<usize>> {
        if items.is_empty() {
            return Ok(None);
        }
        let mut menu = Menu::new(items.iter().map(|item| item.as_ref().to_owned()));
        menu.set_selected(default);
        let term = Term::stdout();
        if !term.is_term() {
            println!("{}", self.format_menu(&menu));
            return Ok(None);
        }
        term.hide_cursor()?;
        let guard = CursorGuard(&term);
        let result = run_menu_loop(&term, &mut menu, self);
        drop(guard);
        result
    }

    /// Окрашивает текст в цвет из палитры Homebrew.
    ///
    /// Коды: red 31, green 32, yellow 33, blue 34, magenta 35, cyan 36,
    /// default 39. В plain-режиме возвращает текст без ANSI.
    ///
    /// ```
    /// use wort::{Color, Output};
    ///
    /// let out = Output::plain();
    /// assert_eq!(out.paint("текст", Color::Green), "текст");
    /// ```
    pub fn paint(&self, text: &str, color: Color) -> String {
        if !self.color_stdout {
            return text.to_owned();
        }
        match color {
            Color::Red => styled(text, Style::new().red(), true),
            Color::Green => styled(text, Style::new().green(), true),
            Color::Yellow => styled(text, Style::new().yellow(), true),
            Color::Blue => styled(text, Style::new().blue(), true),
            Color::Magenta => styled(text, Style::new().magenta(), true),
            Color::Cyan => styled(text, Style::new().cyan(), true),
            Color::Default => format!("\x1b[39m{text}\x1b[0m"),
        }
    }

    #[cfg(test)]
    fn for_test(color_stdout: bool, color_stderr: bool, live: bool) -> Self {
        Self {
            color_stdout,
            color_stderr,
            emoji: true,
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

enum MenuAction {
    Redraw,
    Selected(usize),
    Cancelled,
}

fn handle_menu_key(menu: &mut Menu, key: Key) -> MenuAction {
    match key {
        Key::ArrowUp => {
            menu.previous();
            MenuAction::Redraw
        }
        Key::ArrowDown => {
            menu.next();
            MenuAction::Redraw
        }
        Key::Enter => MenuAction::Selected(menu.selected()),
        Key::Escape | Key::CtrlC | Key::Char('q') | Key::Char('Q') => MenuAction::Cancelled,
        _ => MenuAction::Redraw,
    }
}

struct CursorGuard<'a>(&'a Term);

impl Drop for CursorGuard<'_> {
    fn drop(&mut self) {
        let _ = self.0.show_cursor();
    }
}

fn run_menu_loop(term: &Term, menu: &mut Menu, out: &Output) -> io::Result<Option<usize>> {
    loop {
        println!("{}", out.format_menu(menu));
        io::stdout().flush()?;
        let key = term.read_key()?;
        match handle_menu_key(menu, key) {
            MenuAction::Redraw => term.clear_last_lines(menu.len())?,
            MenuAction::Selected(index) => {
                term.clear_last_lines(menu.len())?;
                return Ok(Some(index));
            }
            MenuAction::Cancelled => {
                term.clear_last_lines(menu.len())?;
                return Ok(None);
            }
        }
    }
}

fn detect_from(
    stdout_is_term: bool,
    stderr_is_term: bool,
    no_color_env: Option<&OsStr>,
    no_emoji_env: Option<&OsStr>,
) -> Output {
    let no_color = no_color_requested(no_color_env);
    Output {
        color_stdout: resolve_color(stdout_is_term, no_color),
        color_stderr: resolve_color(stderr_is_term, no_color),
        emoji: !no_color_requested(no_emoji_env),
        live: stderr_is_term,
    }
}

fn no_color_requested(value: Option<&OsStr>) -> bool {
    value.is_some_and(|v| !v.is_empty())
}

fn status_mark(status: Status) -> &'static str {
    match status {
        Status::Success => "✔︎",
        Status::Upgradable => "↑",
        Status::Warning => "⚠",
        Status::Error => "✘",
        Status::Unavailable => "⊘",
    }
}

fn status_color(status: Status) -> Color {
    match status {
        Status::Success | Status::Upgradable => Color::Green,
        Status::Warning => Color::Yellow,
        Status::Error | Status::Unavailable => Color::Red,
    }
}

fn status_label(status: Status) -> &'static str {
    match status {
        Status::Success => "(ok)",
        Status::Upgradable => "(upgradable)",
        Status::Warning => "(warning)",
        Status::Error => "(error)",
        Status::Unavailable => "(unavailable)",
    }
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
        let tty = detect_from(true, true, None, None);
        assert_eq!(
            tty.format_heading("Step"),
            "\x1b[34m==>\x1b[0m \x1b[1mStep\x1b[0m"
        );
        let env_no_color = detect_from(true, true, Some(OsStr::new("1")), None);
        assert_eq!(env_no_color.format_heading("Step"), "==> Step");
        let empty_env = detect_from(true, true, Some(OsStr::new("")), None);
        assert_eq!(
            empty_env.format_heading("Step"),
            "\x1b[34m==>\x1b[0m \x1b[1mStep\x1b[0m"
        );
        let mixed = detect_from(true, false, None, None);
        assert_eq!(
            mixed.format_heading("Step"),
            "\x1b[34m==>\x1b[0m \x1b[1mStep\x1b[0m"
        );
        assert_eq!(mixed.format_warning("careful"), "Warning: careful");
        let not_tty = detect_from(false, false, None, None);
        assert_eq!(not_tty.format_heading("Step"), "==> Step");
    }

    #[test]
    fn spinner_and_progress_are_hidden_when_not_live() {
        assert!(!Output::plain().live);
        assert!(detect_from(true, true, None, None).live);
        assert!(detect_from(false, true, None, None).live);
        assert!(!detect_from(true, false, None, None).live);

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

    #[test]
    fn palette_matches_homebrew_ansi() {
        let out = Output::for_test(true, true, false);
        assert_eq!(out.paint("x", Color::Red), "\x1b[31mx\x1b[0m");
        assert_eq!(out.paint("x", Color::Green), "\x1b[32mx\x1b[0m");
        assert_eq!(out.paint("x", Color::Yellow), "\x1b[33mx\x1b[0m");
        assert_eq!(out.paint("x", Color::Blue), "\x1b[34mx\x1b[0m");
        assert_eq!(out.paint("x", Color::Magenta), "\x1b[35mx\x1b[0m");
        assert_eq!(out.paint("x", Color::Cyan), "\x1b[36mx\x1b[0m");
        assert_eq!(out.paint("x", Color::Default), "\x1b[39mx\x1b[0m");
        let plain = Output::plain();
        for color in [
            Color::Red,
            Color::Green,
            Color::Yellow,
            Color::Blue,
            Color::Magenta,
            Color::Cyan,
            Color::Default,
        ] {
            assert_eq!(plain.paint("x", color), "x");
        }
    }

    #[test]
    fn status_marks_and_summary_render_with_emoji() {
        let out = Output::for_test(true, true, false);
        assert_eq!(out.status(Status::Success, "done"), "\x1b[32m✔︎\x1b[0m done");
        assert_eq!(
            out.status(Status::Upgradable, "pkg"),
            "\x1b[32m↑\x1b[0m pkg"
        );
        assert_eq!(
            out.status(Status::Warning, "careful"),
            "\x1b[33m⚠\x1b[0m careful"
        );
        assert_eq!(out.status(Status::Error, "boom"), "\x1b[31m✘\x1b[0m boom");
        assert_eq!(out.status(Status::Unavailable, "no"), "\x1b[31m⊘\x1b[0m no");
        assert_eq!(
            out.summary("/opt/homebrew/Cellar/x"),
            "🍺  /opt/homebrew/Cellar/x"
        );

        let plain = Output::plain();
        assert_eq!(plain.status(Status::Success, "done"), "✔︎ done");
        assert_eq!(plain.summary("cellar"), "🍺  cellar");
    }

    #[test]
    fn no_emoji_replaces_marks_with_colored_text_labels() {
        let out = Output::for_test(true, true, false).no_emoji();
        assert_eq!(
            out.status(Status::Success, "done"),
            "done \x1b[32m(ok)\x1b[0m"
        );
        assert_eq!(
            out.status(Status::Upgradable, "pkg"),
            "pkg \x1b[32m(upgradable)\x1b[0m"
        );
        assert_eq!(
            out.status(Status::Warning, "careful"),
            "careful \x1b[33m(warning)\x1b[0m"
        );
        assert_eq!(
            out.status(Status::Error, "boom"),
            "boom \x1b[31m(error)\x1b[0m"
        );
        assert_eq!(
            out.status(Status::Unavailable, "no"),
            "no \x1b[31m(unavailable)\x1b[0m"
        );
        assert_eq!(out.summary("cellar"), "cellar");

        let plain = Output::plain().no_emoji();
        assert_eq!(plain.status(Status::Success, "done"), "done (ok)");
    }

    #[test]
    fn detect_from_reads_no_emoji_env_and_ignores_no_color() {
        let tty = detect_from(true, true, None, None);
        assert_eq!(tty.status(Status::Success, "ok"), "\x1b[32m✔︎\x1b[0m ok");
        let env = detect_from(true, true, None, Some(OsStr::new("1")));
        assert_eq!(env.status(Status::Success, "ok"), "ok \x1b[32m(ok)\x1b[0m");
        let empty_env = detect_from(true, true, None, Some(OsStr::new("")));
        assert_eq!(
            empty_env.status(Status::Success, "ok"),
            "\x1b[32m✔︎\x1b[0m ok"
        );
        let no_color = detect_from(true, true, Some(OsStr::new("1")), None);
        assert_eq!(no_color.status(Status::Success, "ok"), "✔︎ ok");
        let flag = detect_from(true, true, None, Some(OsStr::new("1"))).no_emoji();
        assert_eq!(flag.status(Status::Success, "ok"), "ok \x1b[32m(ok)\x1b[0m");
    }

    #[test]
    fn status_line_aligns_right_label() {
        let out = Output::plain();
        let line = out.status_line_with_width(Status::Success, "Bottle htop", "Verified", 30);
        assert!(line.starts_with("✔︎ Bottle htop"), "line: {line}");
        assert!(line.ends_with("Verified"), "line: {line}");
        assert_eq!(console::measure_text_width(&line), 30);

        let no_emoji = out.no_emoji();
        let line = no_emoji.status_line_with_width(Status::Success, "Bottle htop", "Verified", 30);
        assert!(line.starts_with("Bottle htop (ok)"), "line: {line}");
        assert!(line.ends_with("Verified"), "line: {line}");
        assert_eq!(console::measure_text_width(&line), 30);

        let compact = out.status_line_with_width(Status::Success, "Bottle htop", "Verified", 5);
        assert_eq!(compact, "✔︎ Bottle htop Verified");
    }

    #[test]
    fn menu_navigation_wraps_and_handles_empty() {
        let mut menu = Menu::new(["Exit", "Run demo again"]);
        assert_eq!(menu.selected(), 0);
        menu.next();
        assert_eq!(menu.selected(), 1);
        menu.next();
        assert_eq!(menu.selected(), 0);
        menu.previous();
        assert_eq!(menu.selected(), 1);

        let mut empty = Menu::new(Vec::<String>::new());
        empty.next();
        empty.previous();
        assert_eq!(empty.selected(), 0);
        assert_eq!(empty.len(), 0);
        assert_eq!(Output::plain().format_menu(&empty), "");
    }

    #[test]
    fn format_menu_uses_inverse_when_colored_and_arrow_when_plain() {
        let mut menu = Menu::new(["Exit", "Run demo again"]);
        let plain = Output::plain();
        assert_eq!(plain.format_menu(&menu), "> Exit\n  Run demo again");

        menu.next();
        assert_eq!(plain.format_menu(&menu), "  Exit\n> Run demo again");

        let colored = Output::for_test(true, true, false);
        assert_eq!(
            colored.format_menu(&menu),
            "Exit\n\x1b[7mRun demo again\x1b[0m"
        );

        let no_color = colored.no_color();
        assert_eq!(no_color.format_menu(&menu), "  Exit\n> Run demo again");
    }

    #[test]
    fn menu_key_handling_maps_arrows_enter_and_cancel() {
        let mut menu = Menu::new(["Exit", "Run demo again"]);
        assert!(matches!(
            handle_menu_key(&mut menu, Key::ArrowDown),
            MenuAction::Redraw
        ));
        assert_eq!(menu.selected(), 1);
        assert!(matches!(
            handle_menu_key(&mut menu, Key::ArrowUp),
            MenuAction::Redraw
        ));
        assert_eq!(menu.selected(), 0);
        assert!(matches!(
            handle_menu_key(&mut menu, Key::Enter),
            MenuAction::Selected(0)
        ));
        assert!(matches!(
            handle_menu_key(&mut menu, Key::Escape),
            MenuAction::Cancelled
        ));
        assert!(matches!(
            handle_menu_key(&mut menu, Key::Char('q')),
            MenuAction::Cancelled
        ));
        assert!(matches!(
            handle_menu_key(&mut menu, Key::Char('x')),
            MenuAction::Redraw
        ));
    }
}
