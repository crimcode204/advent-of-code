use std::collections::HashSet;

use aoc_2026::solve;

enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace { a: String, b: String },
    Oct,
    Bksp,
}

fn part_1(raw_input: &str) -> u64 {
    let buttons = parse(raw_input);
    let mut values = HashSet::from([0u64]);

    for first in &buttons {
        let screen_1 = first.press(0);
        values.insert(screen_1);

        for second in &buttons {
            let screen_2 = second.press(screen_1);
            values.insert(screen_2);

            for third in &buttons {
                let screen_3 = third.press(screen_2);
                values.insert(screen_3);
            }
        }
    }

    values.into_iter().sum()
}

fn part_2(raw_input: &str) -> u64 {
    let buttons = parse(raw_input);
    let mut values = HashSet::from([0u64]);

    run_perm(&buttons, 0, &mut values);

    values.into_iter().sum()
}

solve!(part_1, part_2);

fn parse(raw_input: &str) -> Vec<Button> {
    raw_input.split_whitespace().map(Into::into).collect()
}

fn run_perm(buttons: &[Button], screen: u64, values: &mut HashSet<u64>) {
    for button in buttons {
        let new_screen = button.press(screen);

        if new_screen >= 10000 {
            continue;
        }
        if !values.insert(new_screen) {
            continue;
        }

        run_perm(buttons, new_screen, values);
    }
}

impl Button {
    fn press(&self, screen: u64) -> u64 {
        match self {
            Button::Append(a) => format!("{}{}", screen, a).parse().unwrap(),
            Button::Mul(a) => screen * a,
            Button::Div(a) => screen / a,
            Button::Replace { a, b } => screen.to_string().replace(a, b).parse().unwrap(),
            Button::Oct => format!("{screen:o}").parse().unwrap(),
            Button::Bksp => screen / 10,
        }
    }
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        let value = value.trim_matches(['[', ']']);
        if value == "oct" {
            Button::Oct
        } else if value == "bksp" {
            Button::Bksp
        } else if let Some(v) = value.strip_prefix('*') {
            Button::Mul(v.parse().unwrap())
        } else if let Some(v) = value.strip_prefix('/') {
            Button::Div(v.parse().unwrap())
        } else if let Some((a, b)) = value.split_once("->") {
            Button::Replace {
                a: a.to_string(),
                b: b.to_string(),
            }
        } else {
            Button::Append(value.parse().unwrap())
        }
    }
}
