use rand::Rng;
use rand::seq::SliceRandom;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub fn cycle(self) -> Self {
        match self {
            Self::Easy => Self::Medium,
            Self::Medium => Self::Hard,
            Self::Hard => Self::Easy,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Medium => "Medium",
            Self::Hard => "Hard",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ArithmeticProblem {
    pub prompt: String,
    pub answer: i64,
}

pub fn arithmetic(diff: Difficulty, rng: &mut impl Rng) -> ArithmeticProblem {
    let (lo, hi) = match diff {
        Difficulty::Easy => (2, 50),
        Difficulty::Medium => (5, 150),
        Difficulty::Hard => (10, 400),
    };
    let op = rng.gen_range(0..4);
    let a = rng.gen_range(lo..=hi);
    let b = rng.gen_range(lo..=hi);
    let (prompt, answer) = match op {
        0 => (format!("{a} + {b}"), a + b),
        1 => {
            let (x, y) = if a >= b { (a, b) } else { (b, a) };
            (format!("{x} - {y}"), x - y)
        }
        2 => {
            let x = rng.gen_range(2..=25);
            let y = rng.gen_range(2..=25);
            (format!("{x} × {y}"), x * y)
        }
        _ => {
            let y = rng.gen_range(2..=15);
            let q = rng.gen_range(2..=25);
            let x = y * q;
            (format!("{x} ÷ {y}"), q)
        }
    };
    ArithmeticProblem { prompt, answer }
}

#[derive(Clone, Debug)]
pub struct ApproximationProblem {
    pub prompt: String,
    pub answer: i64,
    pub tolerance: i64,
}

pub fn approximation(diff: Difficulty, rng: &mut impl Rng) -> ApproximationProblem {
    let op = rng.gen_range(0..4);
    let (prompt, answer) = match diff {
        Difficulty::Easy => match op {
            0 => {
                let a = rng.gen_range(40..=180);
                let b = rng.gen_range(40..=180);
                (format!("{a} + {b}"), a + b)
            }
            1 => {
                let a = rng.gen_range(80..=350);
                let b = rng.gen_range(20..=a);
                (format!("{a} - {b}"), a - b)
            }
            2 => {
                let a = rng.gen_range(12..=45);
                let b = rng.gen_range(12..=45);
                (format!("{a} × {b}"), a * b)
            }
            _ => {
                let b = rng.gen_range(3..=12);
                let q = rng.gen_range(8..=35);
                let a = b * q;
                (format!("{a} ÷ {b}"), q)
            }
        },
        Difficulty::Medium => match op {
            0 => {
                let a = rng.gen_range(180..=900);
                let b = rng.gen_range(180..=900);
                (format!("{a} + {b}"), a + b)
            }
            1 => {
                let a = rng.gen_range(400..=1800);
                let b = rng.gen_range(50..=a);
                (format!("{a} - {b}"), a - b)
            }
            2 => {
                let a = rng.gen_range(25..=95);
                let b = rng.gen_range(25..=95);
                (format!("{a} × {b}"), a * b)
            }
            _ => {
                let b = rng.gen_range(5..=18);
                let q = rng.gen_range(15..=55);
                let a = b * q;
                (format!("{a} ÷ {b}"), q)
            }
        },
        Difficulty::Hard => match op {
            0 => {
                let a = rng.gen_range(800..=4500);
                let b = rng.gen_range(800..=4500);
                (format!("{a} + {b}"), a + b)
            }
            1 => {
                let a = rng.gen_range(1500..=8000);
                let b = rng.gen_range(200..=a);
                (format!("{a} - {b}"), a - b)
            }
            2 => {
                let a = rng.gen_range(60..=220);
                let b = rng.gen_range(60..=220);
                (format!("{a} × {b}"), a * b)
            }
            _ => {
                let b = rng.gen_range(8..=25);
                let q = rng.gen_range(30..=120);
                let a = b * q;
                (format!("{a} ÷ {b}"), q)
            }
        },
    };
    let tolerance = approximation_tolerance(diff, answer);
    ApproximationProblem {
        prompt,
        answer,
        tolerance,
    }
}

fn approximation_tolerance(diff: Difficulty, answer: i64) -> i64 {
    let mag = answer.abs().max(1);
    match diff {
        Difficulty::Easy => (mag / 10).max(8),
        Difficulty::Medium => (mag / 20).max(15),
        Difficulty::Hard => (mag / 40).max(30),
    }
}

#[derive(Clone, Debug)]
pub struct PercentProblem {
    pub prompt: String,
    pub answer: i64, // tenths of a percent or whole number depending on prompt
    pub tolerance: i64,
}

pub fn percent(diff: Difficulty, rng: &mut impl Rng) -> PercentProblem {
    let base = match diff {
        Difficulty::Easy => rng.gen_range(20..=200),
        Difficulty::Medium => rng.gen_range(50..=800),
        Difficulty::Hard => rng.gen_range(100..=2500),
    };
    let pct = match diff {
        Difficulty::Easy => rng.gen_range(5..=50),
        Difficulty::Medium => rng.gen_range(5..=95),
        Difficulty::Hard => rng.gen_range(3..=97),
    };
    let reverse = rng.gen_bool(0.35);
    if reverse {
        let part = base * pct / 100;
        PercentProblem {
            prompt: format!("{part} is {pct}% of what number?"),
            answer: base,
            tolerance: (base / 50).max(1),
        }
    } else {
        let ans = base * pct / 100;
        PercentProblem {
            prompt: format!("What is {pct}% of {base}?"),
            answer: ans,
            tolerance: (ans / 50).max(1),
        }
    }
}

#[derive(Clone, Debug)]
pub struct FractionProblem {
    pub left: String,
    pub right: String,
    pub left_num: i64,
    pub left_den: i64,
    pub right_num: i64,
    pub right_den: i64,
}

impl FractionProblem {
    pub fn correct_is_left_gt(&self) -> bool {
        self.left_num * self.right_den > self.right_num * self.left_den
    }
}

pub fn fraction(rng: &mut impl Rng) -> FractionProblem {
    let (ln, ld) = rand_frac(rng);
    let (rn, rd) = rand_frac(rng);
    FractionProblem {
        left: format!("{ln}/{ld}"),
        right: format!("{rn}/{rd}"),
        left_num: ln,
        left_den: ld,
        right_num: rn,
        right_den: rd,
    }
}

fn rand_frac(rng: &mut impl Rng) -> (i64, i64) {
    let d = rng.gen_range(2..=12);
    let n = rng.gen_range(1..d);
    (n, d)
}

#[derive(Clone, Debug)]
pub struct FermiProblem {
    pub prompt: String,
    pub answer_order: i32, // log10 approximate
    pub tolerance: i32,
}

pub fn fermi(rng: &mut impl Rng) -> FermiProblem {
    let templates: &[(&str, i32)] = &[
        ("Piano keys on a standard piano (order of magnitude 10^x)", 2),
        ("Seconds in a day (10^x)", 4),
        ("Hair strands on a human head (10^x)", 5),
        ("Commercial flights worldwide per day (10^x)", 4),
        ("Words in an English novel (10^x)", 5),
        ("Grains of sand on a beach you can see (10^x)", 8),
        ("Liters of water in an Olympic pool (10^x)", 6),
        ("Steps to walk 1 mile (10^x)", 3),
    ];
    let (prompt, ans) = templates[rng.gen_range(0..templates.len())];
    FermiProblem {
        prompt: prompt.to_string(),
        answer_order: ans,
        tolerance: 1,
    }
}

pub fn parse_i64(s: &str) -> Option<i64> {
    let t = s.trim().replace(',', "");
    t.parse().ok()
}

pub fn parse_order(s: &str) -> Option<i32> {
    let t = s.trim().to_lowercase();
    if let Ok(v) = t.parse::<i32>() {
        return Some(v);
    }
    if t.starts_with("10^") {
        return t[3..].parse().ok();
    }
    if t.starts_with('e') {
        return t[1..].parse().ok();
    }
    None
}

/// Simple 2D shape as bit grid for mental rotation (4x4).
#[derive(Clone, Debug)]
pub struct BlockShape {
    pub cells: [bool; 16],
}

impl BlockShape {
    pub fn random(rng: &mut impl Rng) -> Self {
        let mut cells = [false; 16];
        let n = rng.gen_range(4..=9);
        let mut indices: Vec<usize> = (0..16).collect();
        indices.shuffle(rng);
        for &i in indices.iter().take(n) {
            cells[i] = true;
        }
        Self { cells }
    }

    pub fn rotate90(&self) -> Self {
        let mut out = [false; 16];
        for r in 0..4 {
            for c in 0..4 {
                out[c * 4 + (3 - r)] = self.cells[r * 4 + c];
            }
        }
        Self { cells: out }
    }

    pub fn mirror(&self) -> Self {
        let mut out = [false; 16];
        for r in 0..4 {
            for c in 0..4 {
                out[r * 4 + (3 - c)] = self.cells[r * 4 + c];
            }
        }
        Self { cells: out }
    }

    pub fn render(&self) -> String {
        let mut s = String::new();
        for r in 0..4 {
            for c in 0..4 {
                s.push(if self.cells[r * 4 + c] { '█' } else { '·' });
                if c < 3 {
                    s.push(' ');
                }
            }
            if r < 3 {
                s.push('\n');
            }
        }
        s
    }

    pub fn same_as(&self, other: &Self) -> bool {
        self.cells == other.cells
    }
}
