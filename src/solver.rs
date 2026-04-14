use std::{collections::HashMap, io};

use rand::{rng, seq::SliceRandom};

use crate::game::{Equation, EquationSpace, GuessResult, check_guess};

#[derive(Debug, Clone)]
pub enum SolverMode {
    Hard,
    Normal,
}

#[derive(Debug, Clone)]
pub struct GuessConfig {
    pub sampling: Option<usize>,
    pub mode: SolverMode,
}

pub struct NerdleSolver {
    guess_length: usize,
    guesses: Vec<Equation>,
    possible: Vec<Equation>,
    equation_space: Vec<Equation>,
}

impl NerdleSolver {
    pub fn new(guess_length: usize, equation_space: EquationSpace) -> Self {
        let equation_space = Equation::load_space(guess_length, equation_space);
        let possible = Equation::load_space(guess_length, EquationSpace::Answers);

        Self {
            guess_length,
            guesses: Vec::new(),
            possible,
            equation_space,
        }
    }

    pub fn save_equations(&self) -> io::Result<()> {
        Equation::save(
            &format!("equations_{}.txt", self.guess_length),
            &self.equation_space
        )
    }

    pub fn update(&mut self, guess: Equation, result: &GuessResult) {
        self.possible.retain(|eq| {
            check_guess(&guess, eq).unwrap() == *result
        });
        self.guesses.push(guess);
    }

    pub fn guess_entropy(&self, config: &GuessConfig) -> Option<(Equation, f64)> {
        let possible_guesses = match config.mode {
            SolverMode::Hard => &self.possible,
            SolverMode::Normal => &self.equation_space,
        };

        let mut best_entropy = 0.0;
        let mut best_guess: Option<&Equation> = None;

        let possible_answers: Vec<&Equation> = sampling_iterator(&self.possible, config.sampling).collect();

        for guess in possible_guesses.iter() {
            let entropy = self.calc_entropy_impl(guess, &possible_answers);
            if entropy >= best_entropy {
                best_entropy = entropy;
                best_guess = Some(guess);
            }
        }

        best_guess.map(|equation| (equation.clone(), best_entropy))
    }

    pub fn calc_entropy(&self, guess: &Equation, sampling: Option<usize>) -> f64 {
        let possible_answers: Vec<&Equation> = sampling_iterator(&self.possible, sampling).collect();
        self.calc_entropy_impl(guess, &possible_answers)
    }

    fn calc_entropy_impl(&self, guess: &Equation, possible_answers: &Vec<&Equation>) -> f64 {
        let mut counts: HashMap<GuessResult, u32> = HashMap::new();

        for answer in possible_answers {
            let result = check_guess(guess, answer).unwrap();
            *counts.entry(result).or_insert(0) += 1;
        }

        let values: Vec<u32> = counts.values().copied().collect();
        let sum = values.iter().sum::<u32>();
        
        values
            .iter()
            .map(|&v| {
                if v == 0 { return 0.0; }
                let p = v as f64 / sum as f64;
                -p * p.ln()
            })
            .sum::<f64>()
    }
}

pub fn sampling_iterator<'a, T>(
    values: &'a [T],
    sampling: Option<usize>
) -> impl Iterator<Item = &'a T> {
    let mut idx: Vec<usize> = (0..values.len()).collect();
    
    if let Some(size) = sampling {
        idx.shuffle(&mut rng());
        idx.truncate(size);
    }

    idx.into_iter().map(|i| &values[i])
}