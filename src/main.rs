use crate::{eval::{Action, Evaluator}, game::{Equation, NerdleGame}, solver::{GuessConfig, SolverMode}};

pub mod eval;
pub mod game;
pub mod solver;

fn main() {
    let guess_length = 8;
    let max_guesses = 6;
    let answer = Equation::new("441/63=7".to_string());

    let sample_game = NerdleGame::new(answer.clone(), guess_length, max_guesses).unwrap();
    let sample_guess = "3*4-10=2";
    println!(
        "Result for sample guess {}: {:?}",
        sample_guess,
        sample_game.check_guess(&Equation::new(sample_guess.to_string())).unwrap()
    );

    let first_action = Action::Fixed(Equation::new("6+4*-1=2".to_string()));
    let normal_action = Action::Computed(GuessConfig {
        mode: SolverMode::Hard,
        sampling: None,
    });
    let mut action_schedule = vec![normal_action; max_guesses];
    action_schedule[0] = first_action;

    let evaluator = Evaluator::new(guess_length, max_guesses, action_schedule);
    let _ = evaluator.run(answer);
}
