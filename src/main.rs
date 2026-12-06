//! A CLI to roll dice.

use ::clap::Parser;
use ::rand::RngExt;
use ::regex::Regex;

/// The regex to for what a dice is.
const REGEX: &'static str = r"(?:\d*d\d+|\d+)(?:[+-]\d+)*";

/// A CLI to any number of roll dice.
/// 
/// Example:
/// 
/// ```Shell
/// $ roll 1d4
/// 3
/// ```
/// 
/// ```Shell
/// $ roll 1d4 1d5
/// - 1d4: 3
/// - 1d5: 2
/// ```
/// 
#[derive(Debug, Parser)]
#[command(version, about)]
#[command(arg_required_else_help = true)]
struct Args {
    /// The dice to roll, must be of the form: `iDn+kDn-...`,
    dice: Vec<String>,
}

fn main() {
    let arguments = Args::parse();
    let regex = Regex::new(REGEX).unwrap();
    let mut rng = ::rand::rng();

    let amount_of_dice_to_roll = arguments.dice.len();
    for arg in arguments.dice {
        if !regex.is_match(&arg) {
            eprintln!("not a valid dice roll: {arg}");
            continue;
        }

        let mut total = 0;
        let mut previous_operator = '+';

        for part in arg.split_inclusive(['+', '-']) {
            let (dice, operator) = match part.chars().last() {
                Some('+' | '-') => part.split_at(part.len() - 1),
                _ => (part, ""),
            };

            let add = match previous_operator {
                '+' => true,
                '-' => false,
                _ => unreachable!(),
            };

            if !operator.is_empty() {
                previous_operator = operator.chars().next().unwrap();
            }

            let (amount, sides) = dice.split_once('d').map_or_else(
                || (1, dice.parse::<usize>().unwrap()),
                |(count, sides)| (
                    if count.is_empty() { 1 } else { count.parse().unwrap() },
                    sides.parse().unwrap(),
                ),
            );

            for _ in 0..amount {
                if add { 
                    total += rng.random_range(1..=sides) as isize;
                } else {
                    total -= rng.random_range(1..=sides) as isize;
                }
            }
        }

        if amount_of_dice_to_roll == 1 {
            println!("{total}")
        } else {
            println!("- {arg}: {total}")
        }
    }
}
