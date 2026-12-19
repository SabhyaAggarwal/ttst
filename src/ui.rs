use std::io::{self, Write};
use std::time::Instant;

use crossterm::cursor::{Hide, MoveTo, SetCursorStyle, Show};
use crossterm::style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor};
use crossterm::terminal::{Clear, ClearType};
use crossterm::queue;

use crate::test::{Mode, Results, Test};

const ACCENT: Color = Color::Yellow;
const DIM: Color = Color::DarkGrey;
const TEXT: Color = Color::White;
const WRONG: Color = Color::Red;
const EXTRA: Color = Color::DarkRed;

pub const MIN_COLS: u16 = 34;
pub const MIN_ROWS: u16 = 10;

fn text_width(cols: u16) -> usize {
    (cols.saturating_sub(6) as usize).clamp(20, 80)
}

fn row(out: &mut impl Write, y: u16) -> io::Result<()> {
    queue!(out, MoveTo(0, y), Clear(ClearType::CurrentLine))
}

fn centered(out: &mut impl Write, cols: u16, y: u16, text: &str, color: Color) -> io::Result<()> {
    let len = text.chars().count() as u16;
    let x = cols.saturating_sub(len) / 2;
    row(out, y)?;
    queue!(out, MoveTo(x, y), SetForegroundColor(color), Print(text), ResetColor)
}

pub fn too_small(out: &mut impl Write, cols: u16, rows: u16) -> io::Result<()> {
    queue!(out, Hide, Clear(ClearType::All))?;
    let y = rows / 2;
    centered(out, cols, y, "terminal too small", WRONG)?;
    centered(out, cols, y + 1, &format!("need {MIN_COLS}x{MIN_ROWS}"), DIM)
}

pub fn mode_label(mode: Mode, punct: bool, nums: bool) -> String {
    let mut s = match mode {
        Mode::Time(t) => format!("time {t}"),
        Mode::Words(w) => format!("words {w}"),
    };
    if punct {
        s.push_str(" · punctuation");
    }
    if nums {
        s.push_str(" · numbers");
    }
    s
}

/// Positions (line, col) of each word after wrapping to `width`.
fn layout(test: &Test, width: usize) -> Vec<(usize, usize)> {
    let mut pos = Vec::with_capacity(test.words.len());
    let (mut line, mut col) = (0usize, 0usize);
    for (i, w) in test.words.iter().enumerate() {
        let mut len = w.chars().count();
        if let Some(t) = test.typed.get(i) {
            len = len.max(t.chars().count());
        }
        if col > 0 && col + len > width {
            line += 1;
            col = 0;
        }
        pos.push((line, col));
        col += len + 1;
    }
    pos
}

pub fn draw_test(out: &mut impl Write, test: &Test, label: &str, cols: u16, rows: u16) -> io::Result<()> {
    let now = Instant::now();
    let width = text_width(cols);
    let left = (cols as usize).saturating_sub(width) / 2;
    let top = (rows / 2).saturating_sub(1);

    centered(out, cols, 1, &format!("ttst · {label}"), DIM)?;

    // status: time left / word count, live wpm & accuracy
    row(out, top - 2)?;
    queue!(out, MoveTo(left as u16, top - 2))?;
    let counter = match test.mode {
        Mode::Time(t) => {
            let left_s = t.saturating_sub(test.elapsed(now).as_secs());
            format!("{left_s}")
        }
        Mode::Words(n) => format!("{}/{}", test.current, n),
    };
    queue!(out, SetForegroundColor(ACCENT), Print(&counter))?;
    if test.start.is_some() {
        if let Some(wpm) = test.live_wpm(now) {
            queue!(out, SetForegroundColor(DIM), Print(format!("   {wpm:.0} wpm")))?;
        }
        if let Some(acc) = test.live_accuracy() {
            queue!(out, SetForegroundColor(DIM), Print(format!("   {acc:.0}%")))?;
        }
    }
    queue!(out, ResetColor)?;

    // words: 3 visible lines, current line kept second once past the first
    let pos = layout(test, width);
    let cur_line = pos[test.current].0;
    let first = cur_line.saturating_sub(1);
    for y in 0..3 {
        row(out, top + y)?;
    }
    let mut cursor = (left as u16, top);
    for (i, word) in test.words.iter().enumerate() {
        let (line, col) = pos[i];
        if line < first {
            continue;
        }
        if line >= first + 3 {
            break;
        }
        let y = top + (line - first) as u16;
        let x = (left + col) as u16;
        queue!(out, MoveTo(x, y))?;

        let target: Vec<char> = word.chars().collect();
        let typed: Vec<char> = test.typed.get(i).map(|t| t.chars().collect()).unwrap_or_default();
        let done = i < test.current;
        let wrong_word = done && typed != target;
        if wrong_word {
            queue!(out, SetAttribute(Attribute::Underlined))?;
        }
        for k in 0..target.len().max(typed.len()) {
            let (ch, color) = match (typed.get(k), target.get(k)) {
                (Some(a), Some(b)) if a == b => (*b, TEXT),
                (Some(_), Some(b)) => (*b, WRONG),
                (Some(a), None) => (*a, EXTRA),
                (None, Some(b)) => (*b, DIM),
                (None, None) => unreachable!(),
            };
            queue!(out, SetForegroundColor(color), Print(ch))?;
        }
        if wrong_word {
            queue!(out, SetAttribute(Attribute::NoUnderline))?;
        }
        if i == test.current {
            cursor = (x + typed.len() as u16, y);
        }
    }
    queue!(out, ResetColor)?;

    centered(out, cols, rows.saturating_sub(2), "tab restart  ·  esc quit", DIM)?;
    queue!(out, MoveTo(cursor.0, cursor.1), SetCursorStyle::BlinkingBar, Show)
}

const DIGITS: [[&str; 3]; 10] = [
    ["╭─╮", "│ │", "╰─╯"],
    ["  ╷", "  │", "  ╵"],
    ["╶─╮", "╭─╯", "╰─╴"],
    ["╶─╮", " ─┤", "╶─╯"],
    ["╷ ╷", "╰─┤", "  ╵"],
    ["╭─╴", "╰─╮", "╶─╯"],
    ["╭─╴", "├─╮", "╰─╯"],
    ["╶─╮", "  │", "  ╵"],
    ["╭─╮", "├─┤", "╰─╯"],
    ["╭─╮", "╰─┤", "╶─╯"],
];

fn big_number(n: u64) -> [String; 3] {
    let mut lines = [String::new(), String::new(), String::new()];
    for (i, d) in n.to_string().chars().enumerate() {
        let g = DIGITS[d.to_digit(10).unwrap() as usize];
        for r in 0..3 {
            if i > 0 {
                lines[r].push(' ');
            }
            lines[r].push_str(g[r]);
        }
    }
    lines
}

pub struct ResultInfo<'a> {
    pub label: &'a str,
    pub previous_best: Option<f64>,
    pub saved: bool,
}

pub fn draw_results(out: &mut impl Write, r: &Results, info: &ResultInfo, cols: u16, rows: u16) -> io::Result<()> {
    queue!(out, Hide)?;
    let width = text_width(cols);
    let left = (cols as usize).saturating_sub(width) / 2;
    let show_graph = rows >= 20 && r.raw_per_sec.len() >= 2;
    let block_h: u16 = 4 + 2 + if show_graph { 9 } else { 0 } + 2;
    let mut y = rows.saturating_sub(block_h) / 2;

    centered(out, cols, 1, &format!("ttst · {}", info.label), DIM)?;

    // big wpm & accuracy
    let wpm = big_number(r.wpm.round() as u64);
    let acc = big_number(r.accuracy.round() as u64);
    let wpm_w = wpm[0].chars().count().max(3);
    let gap = 8;
    let total = wpm_w + gap + acc[0].chars().count() + 2;
    let x0 = (cols as usize).saturating_sub(total) / 2;
    let x1 = x0 + wpm_w + gap;
    row(out, y)?;
    queue!(out, SetForegroundColor(DIM), MoveTo(x0 as u16, y), Print("wpm"), MoveTo(x1 as u16, y), Print("acc"))?;
    for i in 0..3 {
        let yy = y + 1 + i as u16;
        row(out, yy)?;
        queue!(out, SetForegroundColor(ACCENT), MoveTo(x0 as u16, yy), Print(&wpm[i]))?;
        queue!(out, MoveTo(x1 as u16, yy), Print(&acc[i]))?;
        if i == 2 {
            queue!(out, Print(" %"))?;
        }
    }
    y += 5;

    // detail line
    let details: [(&str, String); 4] = [
        ("raw", format!("{:.0}", r.raw)),
        ("consistency", format!("{:.0}%", r.consistency)),
        ("time", format!("{:.0}s", r.secs)),
        ("chars", format!("{}/{}/{}/{}", r.correct, r.incorrect, r.extra, r.missed)),
    ];
    let plain: String = details.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join("   ");
    row(out, y)?;
    queue!(out, MoveTo((cols as usize).saturating_sub(plain.chars().count()) as u16 / 2, y))?;
    for (i, (k, v)) in details.iter().enumerate() {
        if i > 0 {
            queue!(out, Print("   "))?;
        }
        queue!(out, SetForegroundColor(DIM), Print(format!("{k} ")), SetForegroundColor(TEXT), Print(v))?;
    }
    y += 2;

    if show_graph {
        draw_graph(out, r, left as u16, y, width)?;
        y += 9;
    }

    // personal best
    let pb_line = match info.previous_best {
        _ if !info.saved => ("not saved (no correct words)".to_string(), DIM),
        None => ("first test in this mode — personal best set".to_string(), ACCENT),
        Some(pb) if r.wpm > pb => (format!("new personal best!  (was {pb:.0} wpm)"), ACCENT),
        Some(pb) => (format!("personal best {pb:.0} wpm"), DIM),
    };
    centered(out, cols, y, &pb_line.0, pb_line.1)?;

    centered(out, cols, rows.saturating_sub(2), "tab next test  ·  r repeat  ·  esc quit", DIM)?;
    queue!(out, ResetColor)
}

/// Bar chart of raw wpm per second, red marks for seconds with errors.
fn draw_graph(out: &mut impl Write, r: &Results, left: u16, top: u16, width: usize) -> io::Result<()> {
    const H: usize = 6;
    const BARS: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let gutter = 5;
    let avail = width.saturating_sub(gutter);

    // fit samples to available width (bucket average if too many)
    let n = r.raw_per_sec.len();
    let cols = n.min(avail).max(1);
    let bucket = |i: usize| -> (f64, u32) {
        let a = i * n / cols;
        let b = ((i + 1) * n / cols).max(a + 1);
        let v = r.raw_per_sec[a..b].iter().sum::<f64>() / (b - a) as f64;
        let e = r.errors_per_sec[a..b].iter().sum();
        (v, e)
    };
    let data: Vec<(f64, u32)> = (0..cols).map(bucket).collect();
    let bw = (avail / cols).clamp(1, 3);
    let max = data.iter().map(|d| d.0).fold(1.0, f64::max);
    let max = (max / 10.0).ceil() * 10.0;
    let plot_w = (cols * bw) as u16;
    let x0 = left + ((avail as u16).saturating_sub(plot_w)) / 2 + gutter as u16;

    for line in 0..H {
        let y = top + line as u16;
        row(out, y)?;
        if line == 0 {
            queue!(out, MoveTo(x0 - gutter as u16, y), SetForegroundColor(DIM), Print(format!("{:>4}", max as u64)))?;
        }
        if line == H - 1 {
            queue!(out, MoveTo(x0 - gutter as u16, y), SetForegroundColor(DIM), Print(format!("{:>4}", 0)))?;
        }
        queue!(out, MoveTo(x0, y), SetForegroundColor(ACCENT))?;
        let level_from_bottom = H - 1 - line;
        for &(v, _) in &data {
            let eighths = (v / max * (H * 8) as f64).round() as usize;
            let fill = eighths.saturating_sub(level_from_bottom * 8).min(8);
            let ch = BARS[fill];
            for _ in 0..bw {
                queue!(out, Print(ch))?;
            }
        }
    }
    // error markers + axis label
    let y = top + H as u16;
    row(out, y)?;
    queue!(out, MoveTo(x0, y), SetForegroundColor(WRONG))?;
    for &(_, e) in &data {
        let s = if e > 0 { "×" } else { " " };
        for k in 0..bw {
            queue!(out, Print(if k == bw / 2 { s } else { " " }))?;
        }
    }
    let y = y + 1;
    row(out, y)?;
    let caption = "raw wpm per second  ·  × errors";
    let cx = x0 + plot_w.saturating_sub(caption.chars().count() as u16) / 2;
    queue!(out, MoveTo(cx, y), SetForegroundColor(DIM), Print(caption), ResetColor)
}
