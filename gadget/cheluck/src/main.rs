use rand::prelude::*;
use std::env;

use std::process::ExitCode;

const DEFAULT_TRIALS: u32 = 100;

fn longest_run(flips: impl Iterator<Item = u8>) -> u32 {
    let mut last = None;
    let mut current = 0;
    let mut longest = 0;
    for flip in flips {
        current = if last == Some(flip) { current + 1 } else { 1 };
        longest = longest.max(current);
        last = Some(flip);
    }
    longest
}

fn prob_at_least_run(trials: usize, target_run: usize) -> f64 {
    if target_run == 0 {
        return 1.0;
    }
    if trials < target_run {
        return 0.0;
    }

    let mut dp = vec![0.0_f64; target_run];
    let mut achieved_prob = 0.0_f64;

    if target_run == 1 {
        return 1.0;
    }
    dp[1] = 1.0;

    let mut next_dp = vec![0.0_f64; target_run];
    for _ in 2..=trials {
        next_dp.fill(0.0);

        for run in 1..target_run {
            let p = dp[run];
            if p == 0.0 {
                continue;
            }

            if run + 1 == target_run {
                achieved_prob += p * 0.5;
            } else {
                next_dp[run + 1] += p * 0.5;
            }

            next_dp[1] += p * 0.5;
        }

        std::mem::swap(&mut dp, &mut next_dp);
    }

    achieved_prob.clamp(0.0, 1.0)
}

fn accuracy_percent_capped(trials: usize, default_trials: usize) -> f64 {
    if default_trials == 0 {
        return 0.0;
    }
    let ratio = (trials as f64 / default_trials as f64).sqrt();
    (ratio * 100.0).min(100.0)
}

fn luck_coefficient_info(trials: usize, observed_max_run: usize) -> i32 {
    if trials == 0 || observed_max_run == 0 {
        return 0;
    }

    let p = prob_at_least_run(trials, observed_max_run);

    if p <= f64::MIN_POSITIVE {
        return i32::MAX;
    }

    let score = -(2.0 * p).log2();
    score.round() as i32
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let trials = match args.next().as_deref() {
        Some("-h" | "--help") => {
            println!(
                "Usage: cheluck [TRIALS]\nSimulate coin flips and score the longest streak.\n  TRIALS  Positive integer (default: {DEFAULT_TRIALS})\n  -h, --help     Show help\n  -V, --version  Show version"
            );
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version") => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        None => DEFAULT_TRIALS,
        Some(value) => match value.trim().parse::<u32>() {
            Ok(n) if n > 0 && args.next().is_none() => n,
            _ => {
                eprintln!("Expected one positive integer for TRIALS. Try cheluck --help.");
                return ExitCode::from(2);
            }
        },
    };
    let mut rng = rand::rng();
    let longest = longest_run((0..trials).map(|_| rng.random_range(0..=1)));
    let score = luck_coefficient_info(trials as usize, longest as usize);
    let accuracy = accuracy_percent_capped(trials as usize, DEFAULT_TRIALS as usize);
    println!("Luck Coefficient(accuracy {accuracy}%): {score}");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_streaks_at_either_end_and_after_switches() {
        for (flips, expected) in [
            ("1", 1),
            ("0101", 1),
            ("11101", 3),
            ("0111", 3),
            ("0011100", 3),
        ] {
            assert_eq!(longest_run(flips.bytes()), expected);
        }
    }

    #[test]
    fn three_flips_have_two_all_equal_outcomes_out_of_eight() {
        assert_eq!(prob_at_least_run(3, 3), 0.25);
        assert_eq!(luck_coefficient_info(3, 3), 1);
        assert_eq!(luck_coefficient_info(3, 1), -1);
    }

    #[test]
    fn accuracy_is_capped() {
        assert_eq!(accuracy_percent_capped(25, 100), 50.0);
        assert_eq!(accuracy_percent_capped(200, 100), 100.0);
    }
}
