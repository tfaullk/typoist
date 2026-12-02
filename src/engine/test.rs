/*


████████╗██╗   ██╗██████╗  ██████╗ ██╗███████╗████████╗    ██████╗    ██╗    ██████╗ 
╚══██╔══╝╚██╗ ██╔╝██╔══██╗██╔═══██╗██║██╔════╝╚══██╔══╝    ╚════██╗  ███║   ██╔═████╗
   ██║    ╚████╔╝ ██████╔╝██║   ██║██║███████╗   ██║        █████╔╝  ╚██║   ██║██╔██║
   ██║     ╚██╔╝  ██╔═══╝ ██║   ██║██║╚════██║   ██║       ██╔═══╝    ██║   ████╔╝██║
   ██║      ██║   ██║     ╚██████╔╝██║███████║   ██║       ███████╗██╗██║██╗╚██████╔╝
   ╚═╝      ╚═╝   ╚═╝      ╚═════╝ ╚═╝╚══════╝   ╚═╝       ╚══════╝╚═╝╚═╝╚═╝ ╚═════╝

Made with ♥ by tfaullk

*/

use super::stats::Stats;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestMode {
    Time(u64),
    Words(usize),
    Quote,
}

impl TestMode {
    pub fn label(&self) -> String {
        match self {
            TestMode::Time(s) => format!("time {}", s),
            TestMode::Words(n) => format!("words {}", n),
            TestMode::Quote => "quote".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharState {
    #[allow(dead_code)]
    Pending,
    Correct,
    Incorrect,
    Extra,
}

#[derive(Debug, Clone)]
pub struct TypedChar {
    pub actual: char,
    pub state: CharState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestStatus {
    NotStarted,
    Running,
    Finished,
}

pub struct TypingTest {
    pub words: Vec<String>,
    pub typed: Vec<TypedChar>,
    pub cursor: usize,
    pub status: TestStatus,
    pub mode: TestMode,
    pub stats: Stats,
    started_at: Option<Instant>,
    last_sample_at: Option<Instant>,
    target_cache: Vec<char>,
}

impl TypingTest {
    pub fn remaining(&self) -> Option<Duration> {
        match self.mode {
            TestMode::Time(secs) => {
                let total = Duration::from_secs(secs);
                Some(total.saturating_sub(self.stats.elapsed))
            }
            TestMode::Words(_) | TestMode::Quote => None,
        }
    }

    pub fn new(words: Vec<String>, mode: TestMode) -> Self {
        let target_cache = Self::flatten(&words);
        let total_chars = target_cache.len();
        Self {
            words,
            typed: Vec::with_capacity(total_chars),
            cursor: 0,
            status: TestStatus::NotStarted,
            mode,
            stats: Stats::new(),
            started_at: None,
            last_sample_at: None,
            target_cache,
        }
    }

    fn skip_word_on_space(&mut self) -> bool {
        let target = &self.target_cache;
        if self.cursor >= target.len() || target[self.cursor] == ' ' {
            return false;
        }

        let word_start = target[..self.cursor]
            .iter()
            .rposition(|&ch| ch == ' ')
            .map(|idx| idx + 1)
            .unwrap_or(0)
            .min(self.typed.len());

        let has_error = self.typed[word_start..self.cursor]
            .iter()
            .any(|t| matches!(t.state, CharState::Incorrect | CharState::Extra));

        if !has_error {
            return false;
        }

        let mut next_pos = self.cursor;
        while next_pos < target.len() && target[next_pos] != ' '{
            next_pos += 1;
        }
        if next_pos < target.len() && target[next_pos] == ' ' {
            next_pos += 1;
        }

        let skipped = next_pos - self.cursor;
        for &ch in &target[self.cursor..next_pos] {
            self.typed.push(TypedChar {
                actual: ch,
                state: CharState::Incorrect,
            });
        }

        self.cursor = next_pos;
        self.stats.total_keystrokes += skipped;
        self.stats.incorrect_keystrokes += skipped;
        true
    }

    fn flatten(words: &[String]) -> Vec<char> {
        let mut out = Vec::new();
        for (i, w) in words.iter().enumerate() {
            out.extend(w.chars());
            if i != words.len() - 1 {
                out.push(' ');
            }
        }
        out
    }

    pub fn target_chars(&self) -> &[char] {
        &self.target_cache
    }

    // the timer only starts on the first keystroke, like monkeytype
    pub fn start(&mut self) {
        if self.status == TestStatus::NotStarted {
            let now = Instant::now();
            self.started_at = Some(now);
            self.last_sample_at = Some(now);
            self.status = TestStatus::Running;
        }
    }

    pub fn push_char(&mut self, c: char) {
        if self.status == TestStatus::Finished {
            return;
        }
        self.start();

        if c == ' ' && self.skip_word_on_space() {
            self.sample_if_due();
            if self.cursor >= self.target_cache.len() {
                self.finish();
            }
            return;
        }

        let target = self.target_chars();
        let expected = target.get(self.cursor).copied();

        let state = match expected {
            Some(e) if e == c => CharState::Correct,
            Some(_) => CharState::Incorrect,
            None => CharState::Extra,
        };

        self.typed.push(TypedChar { actual: c, state });
        self.cursor += 1;

        self.stats.total_keystrokes += 1;
        match state {
            CharState::Correct => self.stats.correct_keystrokes += 1,
            CharState::Incorrect | CharState::Extra => self.stats.incorrect_keystrokes += 1,
            CharState::Pending => {}
        }
        self.sample_if_due();

        if self.cursor >= self.target_cache.len() {
            self.finish();
        }
    }
    // note: this doesn't undo the mistake in the stats, it's display-only
    pub fn backspace(&mut self) {
        if self.status != TestStatus::Running {
            return;
        } 
        let Some(last) =self.typed.pop() else {
            return;
        };
        self.cursor = self.typed.len();
        self.stats.total_keystrokes = self.stats.total_keystrokes.saturating_sub(1);
        match last.state {
            CharState::Correct => {
                self.stats.correct_keystrokes = self.stats.correct_keystrokes.saturating_sub(1)
            }
            CharState::Incorrect | CharState::Extra => {
                self.stats.incorrect_keystrokes = 
                    self.stats.incorrect_keystrokes.saturating_sub(1)
            }
            CharState::Pending => {}
        }
    }

    // called from the main loop's tick, mostly to keep elapsed time fresh
    // and end timed tests
    pub fn tick(&mut self) {
        if self.status != TestStatus::Running {
            return;
        }
        let Some(started) = self.started_at else {
            return;
        };
        self.stats.elapsed = started.elapsed();
        self.sample_if_due();

        if let TestMode::Time(secs) = self.mode {
            let limit = Duration::from_secs(secs);
            if self.stats.elapsed >= limit {
                self.stats.elapsed = limit;
                self.finish();
            }
        }
    }

    // grab a wpm sample once a second, that's what consistency is built from
    fn sample_if_due(&mut self) {
        let Some(started) = self.started_at else {
            return;
        };
        let now = Instant::now();
        self.stats.elapsed = now.duration_since(started);
        let Some(last) = self.last_sample_at else {
            return;
        };
        if now.duration_since(last) >= Duration::from_secs(1) {
            let wpm = self.stats.wpm();
            self.stats.push_wpm_sample(wpm);
            self.last_sample_at = Some(now);
        }
    }

    pub fn finish(&mut self) {
        if self.status == TestStatus::Finished {
            return;
        }
        if let Some(started) = self.started_at {
            self.stats.elapsed = started.elapsed();
        }
        self.status = TestStatus::Finished;
    }

    pub fn reset(&mut self, new_words: Option<Vec<String>>) {
        if let Some(w) = new_words {
            self.words = w;
        }
        // keep the old capacity around, saves a realloc
        self.target_cache = Self::flatten(&self.words);
        let cap = self.typed.capacity();
        self.typed = Vec::with_capacity(cap);
        self.cursor = 0;
        self.status = TestStatus::NotStarted;
        self.stats = Stats::new();
        self.started_at = None;
        self.last_sample_at = None;
    }
}
