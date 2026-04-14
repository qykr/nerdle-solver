use std::{collections::HashMap, ops::Deref, fs::File, io::{self, BufWriter, Write}};

use meval::eval_str;

pub enum EquationSpace {
    Full,
    Answers,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Equation {
    inner: String,
}

impl Equation {
    pub fn new(equation: String) -> Self {
        Self { inner: equation }
    }

    pub fn validate(&self) -> bool {
        let Some(eq_index) = self.inner.find("=") else {
            return false;
        };

        let expr = &self.inner[..eq_index];
        let Ok(result) = self.inner[eq_index+1..].parse::<i32>() else {
            return false;
        };

        if let Ok(v) = eval_expr(expr) {
            v == result
        } else {
            false
        }
    }

    // TODO: have a better search space (e.g. 6+4*-1=2) instead of having a ton of 0's
    pub fn generate_all(len: usize) -> Vec<Self> {
        let l = (len + 1) / 2;
        let r = len - 2;
        let mut results = Vec::new();

        for equals_pos in l..=r {
            let mut stack: Vec<String> = vec!["".to_string()];

            while let Some(base) = stack.pop() {
                if base.len() == equals_pos {
                    if let Ok(right) = eval_expr(&base) {
                        let right_str = right.to_string();
                        if base.len() + 1 + right_str.len() == len {
                            let candidate = format!("{}={}", base, right_str);
                            results.push(Self::new(candidate));
                        }
                    }
                    continue;
                }

                let last_char = base.chars().last();
                for d in '0'..='9' {
                    stack.push(format!("{}{}", base, d));
                }
                if let Some(last) = last_char {
                    if last.is_ascii_digit() && base.len() < equals_pos - 1 {
                        for op in ['+', '-', '*', '/'] {
                            stack.push(format!("{}{}", base, op));
                        }
                    }
                } else {
                    stack.push("-".to_string());
                    stack.push("+".to_string());
                }
            }
        }
        results
    }

    pub fn generate_answers(len: usize) -> Vec<Self> {
        let l = (len + 1) / 2;
        let r = len - 2;
        let mut results = Vec::new();

        for equals_pos in l..=r {
            let mut stack: Vec<String> = vec!["".to_string()];

            while let Some(base) = stack.pop() {
                if base.len() == equals_pos {
                    if let Ok(right) = eval_expr(&base) {
                        let right_str = right.to_string();
                        if base.len() + 1 + right_str.len() == len {
                            let candidate = format!("{}={}", base, right_str);
                            results.push(Self::new(candidate));
                        }
                    }
                    continue;
                }

                for d in '1'..='9' {
                    stack.push(format!("{}{}", base, d));
                }
                if let Some(last) = base.chars().last() && last.is_ascii_digit() {
                    stack.push(format!("{}0", base));
                    if base.len() < equals_pos - 1 {
                        for op in ['+', '-', '*', '/'] {
                            stack.push(format!("{}{}", base, op));
                        }
                    }
                }
            }
        }
        results
    }

    pub fn save(filename: &str, equations: &Vec<Equation>) -> std::io::Result<()> {
        let file = File::create(format!("data/{filename}"))?;
        let mut writer = BufWriter::new(file);

        for eq in equations {
            writeln!(writer, "{}", &**eq)?;
        }

        writer.flush()?;
        Ok(())
    }

    pub fn load(filename: &str) -> io::Result<Vec<Equation>> {
        let content = std::fs::read_to_string(format!("data/{filename}"))?;
            
        Ok(
            content
                .lines()
                .map(|line| Equation::new(line.to_string()))
                .collect()
        )
    }

    pub fn load_space(guess_length: usize, equation_space: EquationSpace) -> Vec<Equation> {
        let ext = match equation_space {
            EquationSpace::Full => "full",
            EquationSpace::Answers => "answers",
        };
        let filename = format!("equations_{}_{}.txt", guess_length, ext);

        match Equation::load(&filename) {
            Ok(equations) => equations,
            Err(_) => {
                let equations = match equation_space {
                    EquationSpace::Full => Equation::generate_all(guess_length),
                    EquationSpace::Answers => Equation::generate_answers(guess_length),
                };
                Equation::save(&filename, &equations).unwrap();
                equations
            }
        }
    }
}

impl Deref for Equation {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Mark {
    Correct,
    Present,
    Absent
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct GuessResult {
    pub marks: Vec<Mark>,
}

impl GuessResult {
    pub fn new(marks: Vec<Mark>) -> Self {
        Self { marks }
    }

    pub fn correct(len: usize) -> Self {
        Self { marks: vec![Mark::Correct; len] }
    }
}

pub fn check_guess(guess: &Equation, answer: &Equation) -> Result<GuessResult, String> {
    if guess.len() != answer.len() {
        return Err("Guess and answer length mismatch".to_string());
    }

    if guess == answer {
        return Ok(GuessResult::correct(guess.len()));
    }

    let mut result = vec![Mark::Absent; guess.len()];
    let mut counts: HashMap<char, i32> = HashMap::new();

    for c in answer.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    for (i, (g_char, a_char)) in guess.chars().zip(answer.chars()).enumerate() {
        if g_char == a_char {
            result[i] = Mark::Correct;
            if let Some(count) = counts.get_mut(&g_char) {
                *count -= 1;
            }
        }
    }

    for (i, g_char) in guess.chars().enumerate() {
        if result[i] == Mark::Correct {
            continue;
        }

        if let Some(count) = counts.get_mut(&g_char) {
            if *count > 0 {
                result[i] = Mark::Present;
                *count -= 1;
            }
        }
    }

    Ok(GuessResult::new(result))
}

pub struct NerdleGame {
    answer: Equation,
    guesses: Vec<Equation>,
    guess_length: usize,
    max_guesses: usize,
}

impl NerdleGame {
    pub fn new(
        answer: Equation,
        guess_length: usize,
        max_guesses: usize
    ) -> Result<Self, String> {
        if answer.len() == guess_length && answer.validate() {
            Ok(Self {
                answer,
                guesses: Vec::new(),
                guess_length,
                max_guesses,
            })
        } else {
            Err("Failed to validate answer".to_string())
        }
    }

    pub fn guess(&mut self, guess: Equation) -> Result<GuessResult, String> {
        if self.guesses.len() >= self.max_guesses {
            return Err(format!("Too many guesses, max {} guesses", self.max_guesses))
        }

        if guess.len() != self.guess_length {
            return Err(format!("Guess length is incorrect, must be {}", self.guess_length))
        }

        if !guess.validate() {
            return Err("Failed to pass validator check".to_string())
        }

        let result = self.check_guess(&guess);
        self.guesses.push(guess);
        result
    }

    pub fn check_guess(&self, guess: &Equation) -> Result<GuessResult, String> {
        check_guess(guess, &self.answer)
    }
}

pub fn eval_expr(expr: &str) -> Result<i32, String> {
    let result = eval_str(expr).map_err(|_| {
        "Failed to evaluate expression".to_string()
    })?;

    if result < 0.0 {
        return Err("Got a negative number".to_string());
    }

    let rounded = result.round();
    if (rounded - result).abs() < 1e-8 {
        Ok(rounded as i32)
    } else {
        Err(format!("Evaluated to a float: {}", result))
    }
}