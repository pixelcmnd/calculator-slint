use evalexpr::eval_number;
use std::error::Error;
use std::fmt::{self, Display};

#[derive(Debug)]
pub enum CalculatorSequence {
    Number(String),
    Action(CalculatorAction),
}

#[derive(Debug)]
pub enum CalculatorAction {
    Multiply,
    Divide,
    Add,
    Subtract,
}

impl CalculatorAction {
    fn expression_symbol(&self) -> &'static str {
        match self {
            Self::Multiply => " * ",
            Self::Divide => " / ",
            Self::Add => " + ",
            Self::Subtract => " - ",
        }
    }

    fn display_symbol(&self) -> &'static str {
        match self {
            Self::Multiply => " x ",
            _ => self.expression_symbol(),
        }
    }
}

#[derive(Debug, Default)]
pub struct Calculator {
    pub sequence: Vec<CalculatorSequence>,
    just_computed: bool,
}

impl Calculator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn display_text(&self) -> String {
        let display = self.to_string();
        if self.just_computed
            && display.len() > 18
            && let Some(CalculatorSequence::Number(number)) = self.sequence.last()
            && let Ok(value) = number.parse::<f64>()
        {
            let scientific = format!("{value:.11e}");
            if let Some((mantissa, exponent)) = scientific.split_once('e') {
                let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
                return format!("{mantissa}e{exponent}").replace('.', ",");
            }
        }
        display
    }

    pub fn press_key(&mut self, key: &str) -> Result<(), Box<dyn Error>> {
        if self.just_computed {
            if matches!(key, "." | ",")
                || key.bytes().all(|b| b.is_ascii_digit()) && !key.is_empty()
            {
                self.sequence.clear();
            }
            self.just_computed = false;
        }
        match key {
            "CC" => self.sequence.clear(),
            "C" => match self.sequence.last_mut() {
                Some(CalculatorSequence::Number(number)) => {
                    if number.contains(['e', 'E']) {
                        self.sequence.pop();
                    } else {
                        number.pop();
                        if number.is_empty() || number == "-" {
                            self.sequence.pop();
                        }
                    }
                }
                Some(CalculatorSequence::Action(_)) => {
                    self.sequence.pop();
                }
                None => {}
            },
            "=" => self.compute()?,
            "+" | "-" | "x" | "*" | "/" => {
                let action = match key {
                    "+" => CalculatorAction::Add,
                    "-" => CalculatorAction::Subtract,
                    "x" | "*" => CalculatorAction::Multiply,
                    _ => CalculatorAction::Divide,
                };
                match self.sequence.last_mut() {
                    Some(CalculatorSequence::Action(_)) if key == "-" => {
                        self.sequence.push(CalculatorSequence::Number("-".into()));
                    }
                    Some(CalculatorSequence::Action(previous)) => *previous = action,
                    Some(CalculatorSequence::Number(number)) if number != "-" => {
                        self.sequence.push(CalculatorSequence::Action(action));
                    }
                    None if key == "-" => {
                        self.sequence.push(CalculatorSequence::Number("-".into()))
                    }
                    _ => {}
                }
            }
            "%" => {
                if let Some(CalculatorSequence::Number(number)) = self.sequence.last_mut()
                    && number.bytes().any(|b| b.is_ascii_digit())
                    && !number.ends_with('%')
                {
                    number.push('%');
                }
            }
            "," | "." => {
                if let Some(CalculatorSequence::Number(number)) = self.sequence.last_mut() {
                    if !number.contains('.')
                        && !number.contains('%')
                        && !number.contains(['e', 'E'])
                    {
                        if number == "-" {
                            number.push('0');
                        }
                        number.push('.');
                    }
                } else {
                    self.sequence.push(CalculatorSequence::Number("0.".into()));
                }
            }
            digits if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) => {
                if let Some(CalculatorSequence::Number(number)) = self.sequence.last_mut() {
                    if !number.ends_with('%') && !number.contains(['e', 'E']) {
                        number.push_str(digits);
                        normalize_leading_zeros(number);
                    }
                } else {
                    let mut number = digits.to_string();
                    normalize_leading_zeros(&mut number);
                    self.sequence.push(CalculatorSequence::Number(number));
                }
            }
            _ => return Err(format!("Unknown key: {key}").into()),
        }
        Ok(())
    }

    /// percentages after addition or subtraction are relative to the preceding value
    pub fn to_expression(&self) -> String {
        let mut expression = String::new();
        let mut relative_base = None;

        for element in &self.sequence {
            match element {
                CalculatorSequence::Number(number) => {
                    let (digits, percent) = match number.strip_suffix('%') {
                        Some(digits) => (digits, true),
                        None => (number.as_str(), false),
                    };

                    let literal = if digits.ends_with('.') {
                        format!("{digits}0")
                    } else if digits.contains(['.', 'e', 'E']) {
                        digits.to_string()
                    } else {
                        format!("{digits}.0")
                    };

                    let value = if percent {
                        let fraction = format!("({literal} / 100.0)");
                        if let Some(base) = &relative_base {
                            format!("({base}) * {fraction}")
                        } else {
                            fraction
                        }
                    } else {
                        literal
                    };
                    expression.push_str(&value);
                    relative_base = None;
                }

                CalculatorSequence::Action(action) => {
                    relative_base = match action {
                        CalculatorAction::Add | CalculatorAction::Subtract => {
                            Some(expression.clone())
                        }
                        _ => None,
                    };

                    expression.push_str(action.expression_symbol());
                }
            }
        }
        expression
    }

    fn compute(&mut self) -> Result<(), Box<dyn Error>> {
        if !matches!(self.sequence.last(), Some(CalculatorSequence::Number(n)) if n != "-") {
            return Err("Incomplete expression".into());
        }

        let result = eval_number(&self.to_expression())?;

        if !result.is_finite() {
            return Err("Result is not finite".into());
        }

        // keep twelve significant digits to remove artifacts
        let result = format!("{result:.11e}").parse::<f64>()?;
        self.sequence.clear();
        self.sequence
            .push(CalculatorSequence::Number(result.to_string()));
        self.just_computed = true;
        Ok(())
    }
}

fn normalize_leading_zeros(number: &mut String) {
    let sign_len = usize::from(number.starts_with('-'));
    let digits = &number[sign_len..];
    let integer_len = digits.find('.').unwrap_or(digits.len());
    let zeros = digits[..integer_len]
        .bytes()
        .take_while(|&b| b == b'0')
        .count();
    let remove = zeros.min(integer_len.saturating_sub(1));
    number.drain(sign_len..sign_len + remove);
}

fn pretty_number(number: &str) -> String {
    if number.contains(['e', 'E']) {
        return number.replace('.', ",");
    }

    let (number, suffix) = match number.strip_suffix('%') {
        Some(n) => (n, "%"),
        None => (number, ""),
    };

    let (sign, number) = match number.strip_prefix('-') {
        Some(n) => ("-", n),
        None => ("", number),
    };

    let (integer, fraction) = match number.split_once('.') {
        Some((i, f)) => (i, format!(",{f}")),
        None => (number, String::new()),
    };

    let mut formatted = String::new();

    for (index, ch) in integer.chars().enumerate() {
        if index > 0 && (integer.len() - index) % 3 == 0 {
            formatted.push(' ');
        }
        formatted.push(ch);
    }

    format!("{sign}{formatted}{fraction}{suffix}")
}

impl Display for Calculator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.sequence.is_empty() {
            return f.write_str("0");
        }

        for element in &self.sequence {
            match element {
                CalculatorSequence::Number(value) => f.write_str(&pretty_number(value))?,
                CalculatorSequence::Action(action) => f.write_str(action.display_symbol())?,
            }
        }

        Ok(())
    }
}
