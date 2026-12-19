mod store;
mod test;
mod ui;
mod words;

use std::io::{self, BufWriter, Write};
use std::process::ExitCode;
use std::time::Duration;

use crossterm::cursor::{SetCursorStyle, Show};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::terminal::{self, BeginSynchronizedUpdate, Clear, ClearType, EndSynchronizedUpdate};
use crossterm::{execute, queue};

use test::{Mode, Results, Test};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const HELP: &str = "\
ttst — typing speed test for your terminal

USAGE:
    ttst [OPTIONS]

OPTIONS:
    -t, --time <SECS>     timed test (default: 30)
    -w, --words <N>       type a fixed number of words
    -p, --punctuation     add punctuation and capitals
    -n, --numbers         add numbers
    -s, --stats           show your history and personal bests
    -h, --help            show this help
    -V, --version         show version

KEYS:
    tab          restart with new words
    esc          quit
    ctrl+w       delete word (also ctrl/alt+backspace)
    r            repeat the same words (results screen)
";

struct Config {
    mode: Mode,
    punct: bool,
    nums: bool,
}

fn parse_args() -> Result<Option<Config>, String> {
    let mut cfg = Config { mode: Mode::Time(30), punct: false, nums: false };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        // allow combined short flags like -pn
        if a.starts_with('-') && !a.starts_with("--") && a.len() > 2 && a[1..].chars().all(|c| "pn".contains(c)) {
            cfg.punct |= a.contains('p');
            cfg.nums |= a.contains('n');
            continue;
        }
        let mut num = |name: &str| -> Result<u64, String> {
            let v = args.next().ok_or(format!("{name} needs a value"))?;
            match v.parse::<u64>() {
                Ok(n) if (1..=10_000).contains(&n) => Ok(n),
                _ => Err(format!("invalid value for {name}: {v}")),
            }
        };
        match a.as_str() {
            "-t" | "--time" => cfg.mode = Mode::Time(num("--time")?),
            "-w" | "--words" => cfg.mode = Mode::Words(num("--words")? as usize),
            "-p" | "--punctuation" => cfg.punct = true,
            "-n" | "--numbers" => cfg.nums = true,
            "-s" | "--stats" => {
                store::print_stats();
                return Ok(None);
            }
            "-h" | "--help" => {
                print!("{HELP}");
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("ttst {VERSION}");
                return Ok(None);
            }
            other => return Err(format!("unknown option: {other}\n\nRun `ttst --help` for usage.")),
        }
    }
    Ok(Some(cfg))
}

fn history_key(cfg: &Config) -> String {
    let mut k = match cfg.mode {
        Mode::Time(t) => format!("time-{t}"),
        Mode::Words(w) => format!("words-{w}"),
    };
    if cfg.punct {
        k.push_str("-punct");
    }
    if cfg.nums {
        k.push_str("-num");
    }
    k
}

enum Screen {
    Typing(Test),
    Done { test: Test, results: Results, previous_best: Option<f64>, saved: bool },
}

fn restore_terminal() {
    let mut out = io::stdout();
    let _ = execute!(out, SetCursorStyle::DefaultUserShape, Show, terminal::LeaveAlternateScreen);
    let _ = terminal::disable_raw_mode();
}

fn is_quit(k: &KeyEvent) -> bool {
    k.code == KeyCode::Esc
        || (k.modifiers.contains(KeyModifiers::CONTROL) && matches!(k.code, KeyCode::Char('c') | KeyCode::Char('d')))
}

fn run(cfg: &Config) -> io::Result<Option<(f64, f64)>> {
    let mut out = BufWriter::new(io::stdout());
    let label = ui::mode_label(cfg.mode, cfg.punct, cfg.nums);
    let key = history_key(cfg);
    let mut screen = Screen::Typing(Test::new(cfg.mode, cfg.punct, cfg.nums));
    let mut full_clear = true;
    let mut last = None;

    loop {
        let (cols, rows) = terminal::size()?;
        queue!(out, BeginSynchronizedUpdate)?;
        if full_clear {
            queue!(out, Clear(ClearType::All))?;
            full_clear = false;
        }
        if cols < ui::MIN_COLS || rows < ui::MIN_ROWS {
            ui::too_small(&mut out, cols, rows)?;
        } else {
            match &screen {
                Screen::Typing(t) => ui::draw_test(&mut out, t, &label, cols, rows)?,
                Screen::Done { results, previous_best, saved, .. } => {
                    let info = ui::ResultInfo { label: &label, previous_best: *previous_best, saved: *saved };
                    ui::draw_results(&mut out, results, &info, cols, rows)?
                }
            }
        }
        queue!(out, EndSynchronizedUpdate)?;
        out.flush()?;

        if event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Key(k) if k.kind != KeyEventKind::Release => {
                    if is_quit(&k) {
                        return Ok(last);
                    }
                    match &mut screen {
                        Screen::Typing(t) => match k.code {
                            KeyCode::Tab | KeyCode::BackTab => {
                                screen = Screen::Typing(Test::new(cfg.mode, cfg.punct, cfg.nums));
                                full_clear = true;
                            }
                            KeyCode::Backspace
                                if k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                            {
                                t.delete_word()
                            }
                            KeyCode::Backspace => t.backspace(),
                            KeyCode::Char('w' | 'h' | '\x7f') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                                t.delete_word()
                            }
                            KeyCode::Char(' ') => t.space(),
                            KeyCode::Char(c)
                                if !k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                                    && !c.is_control() =>
                            {
                                t.type_char(c)
                            }
                            _ => {}
                        },
                        Screen::Done { test, .. } => match k.code {
                            KeyCode::Tab | KeyCode::BackTab | KeyCode::Enter => {
                                screen = Screen::Typing(Test::new(cfg.mode, cfg.punct, cfg.nums));
                                full_clear = true;
                            }
                            KeyCode::Char('r') => {
                                screen = Screen::Typing(test.repeat(cfg.punct, cfg.nums));
                                full_clear = true;
                            }
                            KeyCode::Char('q') => return Ok(last),
                            _ => {}
                        },
                    }
                }
                Event::Resize(..) => full_clear = true,
                _ => {}
            }
        }

        if let Screen::Typing(t) = &mut screen {
            t.tick(std::time::Instant::now());
            if t.finished() {
                let results = t.results();
                let previous_best = store::best_for(&key);
                let saved = results.correct > 0 && results.wpm > 0.0;
                if saved {
                    store::save(&key, results.wpm, results.raw, results.accuracy);
                }
                last = Some((results.wpm, results.accuracy));
                let Screen::Typing(test) = std::mem::replace(&mut screen, Screen::Typing(Test::new(cfg.mode, false, false))) else {
                    unreachable!()
                };
                screen = Screen::Done { test, results, previous_best, saved };
                full_clear = true;
            }
        }
    }
}

fn main() -> ExitCode {
    let cfg = match parse_args() {
        Ok(Some(c)) => c,
        Ok(None) => return ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ttst: {e}");
            return ExitCode::from(2);
        }
    };

    if let Err(e) = terminal::enable_raw_mode() {
        eprintln!("ttst: could not set up the terminal: {e}");
        return ExitCode::FAILURE;
    }
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        default_hook(info);
    }));
    let _ = execute!(io::stdout(), terminal::EnterAlternateScreen);

    let result = run(&cfg);
    restore_terminal();

    match result {
        Ok(Some((wpm, acc))) => {
            println!("{wpm:.0} wpm · {acc:.0}% accuracy  —  `ttst --stats` for history");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ttst: {e}");
            ExitCode::FAILURE
        }
    }
}
