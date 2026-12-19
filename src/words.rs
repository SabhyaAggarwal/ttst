use rand::seq::SliceRandom;
use rand::Rng;

const COMMON: &[&str] = &[
    "the", "be", "of", "and", "a", "to", "in", "he", "have", "it", "that", "for", "they", "with",
    "as", "not", "on", "she", "at", "by", "this", "we", "you", "do", "but", "from", "or", "which",
    "one", "would", "all", "will", "there", "say", "who", "make", "when", "can", "more", "if",
    "no", "man", "out", "other", "so", "what", "time", "up", "go", "about", "than", "into",
    "could", "state", "only", "new", "year", "some", "take", "come", "these", "know", "see",
    "use", "get", "like", "then", "first", "any", "work", "now", "may", "such", "give", "over",
    "think", "most", "even", "find", "day", "also", "after", "way", "many", "must", "look",
    "before", "great", "back", "through", "long", "where", "much", "should", "well", "people",
    "down", "own", "just", "because", "good", "each", "those", "feel", "seem", "how", "high",
    "too", "place", "little", "world", "very", "still", "nation", "hand", "old", "life", "tell",
    "write", "become", "here", "show", "house", "both", "between", "need", "mean", "call",
    "develop", "under", "last", "right", "move", "thing", "general", "school", "never", "same",
    "another", "begin", "while", "number", "part", "turn", "real", "leave", "might", "want",
    "point", "form", "off", "child", "few", "small", "since", "against", "ask", "late", "home",
    "interest", "large", "person", "end", "open", "public", "follow", "during", "present",
    "without", "again", "hold", "govern", "around", "possible", "head", "consider", "word",
    "program", "problem", "however", "lead", "system", "set", "order", "eye", "plan", "run",
    "keep", "face", "fact", "group", "play", "stand", "increase", "early", "course", "change",
    "help", "line", "city", "put", "close", "case", "force", "meet", "once", "water", "upon",
    "war", "build", "hear", "light", "unite", "live", "every", "country", "bring", "center",
    "let", "side", "try", "provide", "continue", "name", "certain", "power", "pay", "result",
    "question", "study", "woman", "member", "until", "far", "night", "always", "service",
    "away", "report", "something", "company", "week", "church", "toward", "start", "social",
    "room", "figure", "nature", "though", "young", "less", "enough", "almost", "read", "include",
    "president", "nothing", "yet", "better", "big", "boy", "cost", "business", "value",
    "second", "why", "clear", "expect", "family", "complete", "act", "sense", "mind",
    "experience", "art", "next", "near", "direct", "car", "law", "industry", "important",
    "girl", "god", "several", "matter", "usual", "rather", "per", "often", "kind", "among",
    "white", "reason", "action", "return", "foot", "care", "simple", "within", "love", "human",
    "along", "appear", "doctor", "believe", "speak", "active", "student", "month", "drive",
    "concern", "best", "door", "hope", "example", "inform", "body", "ever", "least",
    "probable", "understand", "reach", "effect", "different", "idea", "whole", "control",
    "condition", "field", "pass", "fall", "note", "special", "talk", "particular", "today",
    "measure", "walk", "teach", "low", "hour", "type", "carry", "rate", "remain", "full",
    "street", "easy", "although", "record", "sit", "position", "explain", "sound", "music",
    "table", "garden", "river", "letter", "paper", "story", "learn", "plant", "cover", "food",
    "sun", "four", "thought", "tree", "cross", "farm", "hard", "draw", "left", "mountain",
    "window", "morning", "picture", "travel", "friend", "answer", "listen", "quick", "brown",
];

pub struct WordGen {
    punctuation: bool,
    numbers: bool,
    capitalize_next: bool,
    rng: rand::rngs::ThreadRng,
}

impl WordGen {
    pub fn new(punctuation: bool, numbers: bool) -> Self {
        WordGen { punctuation, numbers, capitalize_next: true, rng: rand::thread_rng() }
    }

    pub fn next_word(&mut self, prev: Option<&str>) -> String {
        if self.numbers && self.rng.gen_bool(0.12) {
            let digits = self.rng.gen_range(1..=4);
            let max = 10u32.pow(digits);
            return self.rng.gen_range(0..max).to_string();
        }
        // avoid immediate repeats
        let mut w = *COMMON.choose(&mut self.rng).unwrap();
        while Some(w) == prev {
            w = COMMON.choose(&mut self.rng).unwrap();
        }
        let mut w = w.to_string();
        if !self.punctuation {
            return w;
        }
        if self.capitalize_next {
            let mut c = w.chars();
            w = match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => w,
            };
            self.capitalize_next = false;
        }
        let roll: f64 = self.rng.gen();
        if roll < 0.08 {
            w.push('.');
            self.capitalize_next = true;
        } else if roll < 0.16 {
            w.push(',');
        } else if roll < 0.19 {
            w.push('?');
            self.capitalize_next = true;
        } else if roll < 0.21 {
            w.push('!');
            self.capitalize_next = true;
        } else if roll < 0.23 {
            w.push(';');
        } else if roll < 0.25 {
            w = format!("\"{w}\"");
        } else if roll < 0.27 {
            w = format!("({w})");
        } else if roll < 0.28 {
            w.push(':');
        } else if roll < 0.29 {
            w = format!("{w}'s");
        }
        w
    }

    pub fn generate(&mut self, n: usize) -> Vec<String> {
        let mut out: Vec<String> = Vec::with_capacity(n);
        for _ in 0..n {
            let w = self.next_word(out.last().map(|s| s.as_str()));
            out.push(w);
        }
        if self.punctuation {
            // end on a full stop for a tidy finish in word mode
            if let Some(last) = out.last_mut() {
                if !last.ends_with(['.', '?', '!']) {
                    let trimmed = last.trim_end_matches([',', ';', ':']).to_string();
                    *last = trimmed + ".";
                }
            }
        }
        out
    }
}
