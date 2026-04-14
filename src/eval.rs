use crate::{game::{Equation, EquationSpace, GuessResult, NerdleGame}, solver::{GuessConfig, NerdleSolver}};

#[derive(Debug, Clone)]
pub enum Action {
    Fixed(Equation),
    Computed(GuessConfig),
}

#[derive(Debug)]
pub struct EvalResult {
    pub won: bool,
    pub answer: Equation,
    pub guesses: Vec<Equation>,
    pub results: Vec<GuessResult>,
    pub entropies: Vec<f64>,
}

pub struct Evaluator {
    guess_length: usize,
    max_guesses: usize,
    action_schedule: Vec<Action>,
}

impl Evaluator {
    pub fn new(guess_length: usize, max_guesses: usize, action_schedule: Vec<Action>) -> Self {
        Self { guess_length, max_guesses, action_schedule }
    }

    pub fn run(&self, answer: Equation) -> EvalResult {
        let mut game = NerdleGame::new(answer.clone(), self.guess_length, self.max_guesses).unwrap();
        let mut solver = NerdleSolver::new(self.guess_length, EquationSpace::Answers);

        let mut guesses: Vec<Equation> = Vec::new();
        let mut results: Vec<GuessResult> = Vec::new();
        let mut entropies: Vec<f64> = Vec::new();

        for guess_num in 0..self.max_guesses {
            let (guess, entropy) = match &self.action_schedule[guess_num] {
                Action::Fixed(guess) => (guess.clone(), solver.calc_entropy(guess, None)),
                Action::Computed(config) => solver.guess_entropy(&config).unwrap(),
            };

            println!("Guess {} {:?}", guess_num + 1, &guess);

            let result = game.guess(guess.clone()).unwrap();
            
            guesses.push(guess.clone());
            entropies.push(entropy);
            results.push(result.clone());

            if result == GuessResult::correct(guess.len()) {
                results.push(result);
                println!("Nerdle won in {} guesses", guess_num + 1);
                return EvalResult {
                    won: true,
                    answer,
                    guesses,
                    results,
                    entropies,
                }
            }

            solver.update(guess.clone(), &result);
            println!("Result {} {:?}", guess_num + 1, &result);
        }

        println!("Nerdle failed");
        EvalResult {
            won: false,
            answer,
            guesses,
            results,
            entropies,
        }
    }
}