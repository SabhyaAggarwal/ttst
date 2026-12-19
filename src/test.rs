use std::time::{Duration, Instant};

use crate::words::WordGen;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Time(u64),
    Words(usize),
}

#[derive(Clone, Copy, Default)]
struct Sample {
    chars: u32,
    errors: u32,
}

pub struct Test {
    pub mode: Mode,
    pub words: Vec<String>,
    pub typed: Vec<String>,
    pub current: usize,
    pub start: Option<Instant>,
    pub end: Option<Instant>,
    gen: WordGen,
    keystrokes: u32,
    correct_keystrokes: u32,
    errors: u32,
    samples: Vec<Sample>,
    sampled_chars: u32,
    sampled_errors: u32,
}

pub struct Results {
    pub wpm: f64,
    pub raw: f64,
    pub accuracy: f64,
    pub consistency: f64,
    pub secs: f64,
    pub correct: usize,
    pub incorrect: usize,
    pub extra: usize,
    pub missed: usize,
    pub raw_per_sec: Vec<f64>,
    pub errors_per_sec: Vec<u32>,
}

impl Test {
    pub fn new(mode: Mode, punctuation: bool, numbers: bool) -> Self {
        let mut gen = WordGen::new(punctuation, numbers);
        let n = match mode {
            Mode::Time(_) => 120,
            Mode::Words(n) => n,
        };
        let words = gen.generate(n);
        Self::with_words(mode, words, gen)
    }

    /// Same word list again (for "repeat test").
    pub fn repeat(&self, punctuation: bool, numbers: bool) -> Self {
        Self::with_words(self.mode, self.words.clone(), WordGen::new(punctuation, numbers))
    }

    fn with_words(mode: Mode, words: Vec<String>, gen: WordGen) -> Self {
        Test {
            mode,
            words,
            typed: vec![String::new()],
            current: 0,
            start: None,
            end: None,
            gen,
            keystrokes: 0,
            correct_keystrokes: 0,
            errors: 0,
            samples: Vec::new(),
            sampled_chars: 0,
            sampled_errors: 0,
        }
    }

    pub fn finished(&self) -> bool {
        self.end.is_some()
    }

    pub fn elapsed(&self, now: Instant) -> Duration {
        match (self.start, self.end) {
            (Some(s), Some(e)) => e - s,
            (Some(s), None) => now - s,
            _ => Duration::ZERO,
        }
    }

    fn begin(&mut self) {
        if self.start.is_none() {
            self.start = Some(Instant::now());
        }
    }

    pub fn type_char(&mut self, c: char) {
        if self.finished() {
            return;
        }
        self.begin();
        let target = &self.words[self.current];
        let idx = self.typed[self.current].chars().count();
        let ok = target.chars().nth(idx) == Some(c);
        self.keystrokes += 1;
        if ok {
            self.correct_keystrokes += 1;
        } else {
            self.errors += 1;
        }
        self.typed[self.current].push(c);

        // last word in word mode finishes as soon as it's correct
        if let Mode::Words(_) = self.mode {
            if self.current + 1 == self.words.len() && self.typed[self.current] == self.words[self.current] {
                self.finish(Instant::now());
            }
        }
    }

    pub fn space(&mut self) {
        if self.finished() || self.typed[self.current].is_empty() {
            return;
        }
        self.keystrokes += 1;
        if self.typed[self.current] == self.words[self.current] {
            self.correct_keystrokes += 1;
        } else {
            self.errors += 1;
        }
        if self.current + 1 == self.words.len() {
            if let Mode::Words(_) = self.mode {
                self.finish(Instant::now());
                return;
            }
        }
        self.current += 1;
        self.typed.push(String::new());
        if let Mode::Time(_) = self.mode {
            if self.current + 60 > self.words.len() {
                let more = self.gen.generate(60);
                self.words.extend(more);
            }
        }
    }

    pub fn backspace(&mut self) {
        if self.finished() {
            return;
        }
        if self.typed[self.current].pop().is_none() {
            self.back_to_previous();
        }
    }

    pub fn delete_word(&mut self) {
        if self.finished() {
            return;
        }
        if self.typed[self.current].is_empty() && !self.back_to_previous() {
            return;
        }
        self.typed[self.current].clear();
    }

    /// Step back into the previous word, only allowed if it was typed wrong.
    fn back_to_previous(&mut self) -> bool {
        if self.current > 0 && self.typed[self.current - 1] != self.words[self.current - 1] {
            self.typed.pop();
            self.current -= 1;
            true
        } else {
            false
        }
    }

    /// Called regularly; records per-second samples and ends timed tests.
    pub fn tick(&mut self, now: Instant) {
        let Some(start) = self.start else { return };
        if self.finished() {
            return;
        }
        if let Mode::Time(secs) = self.mode {
            if now - start >= Duration::from_secs(secs) {
                self.finish(start + Duration::from_secs(secs));
                return;
            }
        }
        let whole = (now - start).as_secs() as usize;
        while self.samples.len() < whole {
            self.push_sample();
        }
    }

    fn push_sample(&mut self) {
        let chars = self.keystrokes - self.sampled_chars;
        let errors = self.errors - self.sampled_errors;
        self.samples.push(Sample { chars, errors });
        self.sampled_chars = self.keystrokes;
        self.sampled_errors = self.errors;
    }

    fn finish(&mut self, at: Instant) {
        let start = self.start.unwrap_or(at);
        let whole = (at - start).as_secs() as usize;
        while self.samples.len() < whole {
            self.push_sample();
        }
        // partial last second (word mode)
        if self.keystrokes > self.sampled_chars {
            self.push_sample();
        }
        self.end = Some(at);
    }

    /// Characters that count towards WPM: correct words plus their spaces,
    /// plus a correctly typed prefix of the word in progress.
    fn correct_chars(&self) -> usize {
        let mut n = 0;
        for i in 0..self.typed.len() {
            let (t, w) = (&self.typed[i], &self.words[i]);
            let len = w.chars().count();
            if i < self.current {
                if t == w {
                    n += len + 1;
                }
            } else if w.starts_with(t.as_str()) {
                n += t.chars().count();
            }
        }
        n
    }

    fn raw_chars(&self) -> usize {
        self.typed.iter().map(|t| t.chars().count()).sum::<usize>() + self.current
    }

    pub fn live_wpm(&self, now: Instant) -> Option<f64> {
        let secs = self.elapsed(now).as_secs_f64();
        if secs < 1.0 {
            return None;
        }
        Some(self.correct_chars() as f64 / 5.0 / (secs / 60.0))
    }

    pub fn live_accuracy(&self) -> Option<f64> {
        if self.keystrokes == 0 {
            None
        } else {
            Some(self.correct_keystrokes as f64 / self.keystrokes as f64 * 100.0)
        }
    }

    pub fn results(&self) -> Results {
        let secs = self.elapsed(Instant::now()).as_secs_f64().max(0.001);
        let mins = secs / 60.0;
        let wpm = self.correct_chars() as f64 / 5.0 / mins;
        let raw = self.raw_chars() as f64 / 5.0 / mins;
        let accuracy = self.live_accuracy().unwrap_or(0.0);

        let (mut correct, mut incorrect, mut extra, mut missed) = (0, 0, 0, 0);
        for i in 0..self.typed.len() {
            let t: Vec<char> = self.typed[i].chars().collect();
            let w: Vec<char> = self.words[i].chars().collect();
            for k in 0..t.len().max(w.len()) {
                match (t.get(k), w.get(k)) {
                    (Some(a), Some(b)) if a == b => correct += 1,
                    (Some(_), Some(_)) => incorrect += 1,
                    (Some(_), None) => extra += 1,
                    // untouched chars of the word in progress aren't "missed"
                    (None, Some(_)) if i < self.current => missed += 1,
                    _ => {}
                }
            }
        }

        // per-second raw wpm; scale the final partial second
        let full_secs = secs.floor() as usize;
        let raw_per_sec: Vec<f64> = self
            .samples
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let span = if i >= full_secs { (secs - full_secs as f64).max(0.2) } else { 1.0 };
                s.chars as f64 / 5.0 * 60.0 / span
            })
            .collect();
        let errors_per_sec = self.samples.iter().map(|s| s.errors).collect();

        let consistency = if raw_per_sec.len() > 1 {
            let mean = raw_per_sec.iter().sum::<f64>() / raw_per_sec.len() as f64;
            if mean > 0.0 {
                let var = raw_per_sec.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / raw_per_sec.len() as f64;
                (100.0 - var.sqrt() / mean * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            }
        } else {
            100.0
        };

        Results { wpm, raw, accuracy, consistency, secs, correct, incorrect, extra, missed, raw_per_sec, errors_per_sec }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed(words: &[&str], mode: Mode) -> Test {
        Test::with_words(mode, words.iter().map(|s| s.to_string()).collect(), WordGen::new(false, false))
    }

    fn type_str(t: &mut Test, s: &str) {
        for c in s.chars() {
            if c == ' ' { t.space() } else { t.type_char(c) }
        }
    }

    #[test]
    fn word_mode_finishes_on_last_correct_word() {
        let mut t = fixed(&["hello", "world"], Mode::Words(2));
        type_str(&mut t, "hello world");
        assert!(t.finished());
        let r = t.results();
        assert_eq!(r.correct, 10);
        assert_eq!(r.incorrect + r.extra + r.missed, 0);
        assert_eq!(r.accuracy, 100.0);
    }

    #[test]
    fn errors_and_backspace() {
        let mut t = fixed(&["abc", "def", "ghi"], Mode::Words(3));
        type_str(&mut t, "abx def ");
        assert_eq!(t.current, 2);
        // "def" was correct, so backspace can't step back into it
        t.backspace();
        assert_eq!(t.current, 2);
        // a wrong word can be revisited
        let mut t = fixed(&["abc", "def"], Mode::Words(2));
        type_str(&mut t, "abx ");
        t.backspace();
        assert_eq!(t.current, 0);
        t.backspace();
        type_str(&mut t, "c def");
        assert!(t.finished());
        let r = t.results();
        assert_eq!(r.correct, 6);
        assert!(r.accuracy < 100.0);
    }

    #[test]
    fn extra_and_missed() {
        let mut t = fixed(&["ab", "cd", "ef"], Mode::Words(3));
        type_str(&mut t, "abz c ");
        let r = t.results();
        assert_eq!(r.extra, 1);
        assert_eq!(r.missed, 1);
    }

    #[test]
    fn space_on_empty_word_ignored() {
        let mut t = fixed(&["ab", "cd"], Mode::Words(2));
        t.space();
        assert_eq!(t.current, 0);
        assert!(t.start.is_none());
    }

    #[test]
    fn delete_word() {
        let mut t = fixed(&["abc", "def"], Mode::Words(2));
        type_str(&mut t, "ab");
        t.delete_word();
        assert_eq!(t.typed[0], "");
    }
}
