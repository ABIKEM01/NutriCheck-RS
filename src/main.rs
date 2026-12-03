//! NutriCheck-RS: a console nutrition tracker written in Rust.
//!
//! It loads a list of Nigerian and Brazilian foods from `foods.csv`, lets you
//! search the list, add foods to a day's meals with any number of servings,
//! and prints a report comparing the day's totals with daily targets.
//!
//! Run it from the project folder with:  cargo run

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

// ---------------------------------------------------------------------------
// Settings (immutable constants)
// ---------------------------------------------------------------------------

/// Path to the food data file.
const FOOD_FILE: &str = "foods.csv";

/// The most servings of one food allowed in a single entry.
const MAX_SERVINGS: f64 = 10.0;

/// How many search results to show at once.
const MAX_RESULTS: usize = 5;

/// The nutrients we track, in the order they appear in the report.
const NUTRIENTS: [&str; 5] = ["calories", "protein_g", "carbs_g", "fat_g", "sodium_mg"];

// ---------------------------------------------------------------------------
// Data structures
// ---------------------------------------------------------------------------

/// One food from the CSV file. All nutrient values are per serving.
#[derive(Debug, Clone)]
struct Food {
    name: String,
    category: String,
    serving: String,
    calories: f64,
    protein_g: f64,
    carbs_g: f64,
    fat_g: f64,
    sodium_mg: f64,
}

impl Food {
    /// Builds a Food from one line of the CSV file.
    ///
    /// `line` is borrowed as a string slice (&str). `split(',')` gives back
    /// more slices pointing into the same line, so nothing is copied until we
    /// turn them into owned Strings. Returns an error message if the line is
    /// malformed.
    fn from_csv_line(line: &str) -> Result<Food, String> {
        let fields: Vec<&str> = line.split(',').map(|f| f.trim()).collect();
        if fields.len() != 8 {
            return Err(format!("expected 8 fields, found {}", fields.len()));
        }

        // Parse the numeric columns, which are the last five fields: a slice.
        let mut numbers = [0.0_f64; 5];
        for (i, text) in fields[3..].iter().enumerate() {
            numbers[i] = text
                .parse::<f64>()
                .map_err(|_| format!("'{}' is not a number", text))?;
        }

        Ok(Food {
            name: fields[0].to_string(),
            category: fields[1].to_string(),
            serving: fields[2].to_string(),
            calories: numbers[0],
            protein_g: numbers[1],
            carbs_g: numbers[2],
            fat_g: numbers[3],
            sodium_mg: numbers[4],
        })
    }

    /// Returns the value of one nutrient by name, or 0.0 for an unknown name.
    fn nutrient(&self, name: &str) -> f64 {
        match name {
            "calories" => self.calories,
            "protein_g" => self.protein_g,
            "carbs_g" => self.carbs_g,
            "fat_g" => self.fat_g,
            "sodium_mg" => self.sodium_mg,
            _ => 0.0,
        }
    }
}

/// One entry in the day's meal log: which food and how many servings.
struct MealEntry {
    food: Food,
    servings: f64,
}

/// The foods eaten today. Methods that change the log take `&mut self`;
/// methods that only read it take `&self`.
struct MealLog {
    entries: Vec<MealEntry>,
}

impl MealLog {
    /// Creates an empty meal log.
    fn new() -> MealLog {
        MealLog { entries: Vec::new() }
    }

    /// Adds a food to the log. The Food is moved into the log, which then
    /// owns it, so the caller passes a clone if it still needs its own copy.
    fn add(&mut self, food: Food, servings: f64) {
        self.entries.push(MealEntry { food, servings });
    }

    /// Removes the most recent entry and gives it back to the caller, or
    /// returns None if the log is empty.
    fn undo(&mut self) -> Option<MealEntry> {
        self.entries.pop()
    }

    /// Adds up each nutrient across every entry, scaled by servings, and
    /// returns the totals in a HashMap keyed by nutrient name.
    fn totals(&self) -> HashMap<&'static str, f64> {
        let mut totals: HashMap<&'static str, f64> = HashMap::new();
        for entry in &self.entries {
            for nutrient in NUTRIENTS {
                *totals.entry(nutrient).or_insert(0.0) +=
                    entry.food.nutrient(nutrient) * entry.servings;
            }
        }
        totals
    }

    /// Returns true when nothing has been logged yet.
    fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

// ---------------------------------------------------------------------------
// Functions
// ---------------------------------------------------------------------------

/// Reads the CSV file and returns every valid food. The header line is
/// skipped, and bad lines are reported and skipped instead of stopping the
/// program. Returns an error if the file can't be read at all.
fn load_foods(path: &str) -> Result<Vec<Food>, String> {
    let contents =
        fs::read_to_string(path).map_err(|e| format!("could not read {}: {}", path, e))?;

    let mut foods = Vec::new();
    for (line_number, line) in contents.lines().enumerate().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        match Food::from_csv_line(line) {
            Ok(food) => foods.push(food),
            Err(message) => println!("Skipping line {}: {}", line_number + 1, message),
        }
    }
    Ok(foods)
}

/// Returns the daily target for each nutrient as a HashMap.
fn daily_targets() -> HashMap<&'static str, f64> {
    HashMap::from([
        ("calories", 2000.0),
        ("protein_g", 50.0),
        ("carbs_g", 275.0),
        ("fat_g", 78.0),
        ("sodium_mg", 2300.0),
    ])
}

/// Returns a friendly label for a nutrient name, used in the report.
fn label(nutrient: &str) -> &'static str {
    match nutrient {
        "calories" => "Calories (kcal)",
        "protein_g" => "Protein (g)",
        "carbs_g" => "Carbohydrates (g)",
        "fat_g" => "Fat (g)",
        "sodium_mg" => "Sodium (mg)",
        _ => "Unknown",
    }
}

/// Decides how a total compares with its target. For fat and sodium going
/// over is the warning; for the others, falling short is the concern.
/// `if` is an expression in Rust, so the whole chain produces the value.
fn nutrient_status(nutrient: &str, total: f64, target: f64) -> &'static str {
    let percent = total / target * 100.0;
    let is_limit = nutrient == "fat_g" || nutrient == "sodium_mg";

    if is_limit && percent > 100.0 {
        "Over the limit"
    } else if percent > 110.0 {
        "Above target"
    } else if percent >= 80.0 {
        "On track"
    } else if percent >= 50.0 {
        "A bit low"
    } else {
        "Low"
    }
}

/// Prints the numbered food list, grouped by category. The list is borrowed
/// as a slice (&[Food]) because this function only needs to read it.
fn show_foods(foods: &[Food]) {
    let mut current_category = "";
    println!("\nAvailable foods");
    for (i, food) in foods.iter().enumerate() {
        if food.category != current_category {
            current_category = &food.category;
            println!("\n {}", current_category);
        }
        println!("  {:>2}. {:<28} {}", i + 1, food.name, food.serving);
    }
}

/// Finds foods whose name contains the search text (ignoring case) and
/// returns their positions in the list.
fn search_foods(foods: &[Food], text: &str) -> Vec<usize> {
    let needle = text.to_lowercase();
    foods
        .iter()
        .enumerate()
        .filter(|(_, food)| food.name.to_lowercase().contains(&needle))
        .map(|(i, _)| i)
        .collect()
}

/// Prints search results, showing only the first MAX_RESULTS matches by
/// taking a slice of the results vector.
fn print_search_results(foods: &[Food], matches: &[usize]) {
    if matches.is_empty() {
        println!("No foods matched.");
        return;
    }
    let shown = &matches[..matches.len().min(MAX_RESULTS)];
    for &i in shown {
        println!("  {:>2}. {:<28} {}", i + 1, foods[i].name, foods[i].serving);
    }
    if matches.len() > shown.len() {
        println!("  ...and {} more. Try a longer search.", matches.len() - shown.len());
    }
}

/// Turns what the user typed into a position in the food list. Accepts a
/// list number or part of a name that matches exactly one food.
fn choose_food(foods: &[Food], choice: &str) -> Result<usize, String> {
    if let Ok(number) = choice.parse::<usize>() {
        return if number >= 1 && number <= foods.len() {
            Ok(number - 1)
        } else {
            Err(format!("Choose a number from 1 to {}.", foods.len()))
        };
    }
    let matches = search_foods(foods, choice);
    match matches.len() {
        0 => Err("No food matched that name. Try option 1 to see the list.".to_string()),
        1 => Ok(matches[0]),
        n => Err(format!("{} foods matched. Please be more specific or use the number.", n)),
    }
}

/// Checks that a serving amount is a number greater than zero and no more
/// than MAX_SERVINGS.
fn parse_servings(text: &str) -> Result<f64, String> {
    let servings: f64 = text
        .parse()
        .map_err(|_| "Servings must be a number, like 1 or 0.5.".to_string())?;
    if servings <= 0.0 {
        Err("Servings must be greater than zero.".to_string())
    } else if servings > MAX_SERVINGS {
        Err(format!("Please enter {} servings or fewer.", MAX_SERVINGS))
    } else {
        Ok(servings)
    }
}

/// Asks the user which food to add and how many servings, then adds it to
/// the log. The log is borrowed mutably because this function changes it.
fn prompt_add_food(foods: &[Food], log: &mut MealLog) {
    let choice = read_input("Food number or name: ");
    let index = match choose_food(foods, &choice) {
        Ok(index) => index,
        Err(message) => {
            println!("{}", message);
            return;
        }
    };
    match parse_servings(&read_input("Servings (e.g. 1 or 0.5): ")) {
        Ok(servings) => {
            // clone() gives the log its own copy, so `foods` keeps the original.
            log.add(foods[index].clone(), servings);
            println!("Added {} x {}.", servings, foods[index].name);
        }
        Err(message) => println!("{}", message),
    }
}

/// Prints today's meals and how each nutrient compares with its target.
fn print_report(log: &MealLog) {
    if log.is_empty() {
        println!("\nNothing logged yet. Add a food first.");
        return;
    }

    println!("\nToday's meals");
    for entry in &log.entries {
        println!("  - {} x {}", entry.food.name, entry.servings);
    }

    let totals = log.totals();
    let targets = daily_targets();
    println!("\nDaily report");
    println!("  {:<18} {:>8} {:>8} {:>5}  Status", "Nutrient", "Total", "Target", "%");
    for nutrient in NUTRIENTS {
        let total = totals[nutrient];
        let target = targets[nutrient];
        let percent = (total / target * 100.0).round() as i64;
        println!(
            "  {:<18} {:>8.1} {:>8.0} {:>4}%  {}",
            label(nutrient),
            total,
            target,
            percent,
            nutrient_status(nutrient, total, target)
        );
    }
}

/// Prints a prompt and returns the trimmed line the user typed.
/// Returns "q" if input ends, so the program can exit cleanly.
fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().expect("could not flush output");
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => "q".to_string(),
        Ok(_) => line.trim().to_string(),
    }
}

/// Loads the foods and runs the menu until the user chooses to quit.
fn main() {
    let foods = match load_foods(FOOD_FILE) {
        Ok(foods) if !foods.is_empty() => foods,
        Ok(_) => {
            println!("{} has no foods in it.", FOOD_FILE);
            return;
        }
        Err(message) => {
            println!("Error: {}", message);
            return;
        }
    };

    let mut log = MealLog::new();
    println!("Welcome to NutriCheck-RS! Loaded {} foods.", foods.len());

    loop {
        println!("\n1) Show foods  2) Search  3) Add food  4) View report  5) Undo last  q) Quit");
        let choice = read_input("Choose an option: ").to_lowercase();

        match choice.as_str() {
            "1" => show_foods(&foods),
            "2" => {
                let text = read_input("Search for: ");
                print_search_results(&foods, &search_foods(&foods, &text));
            }
            "3" => prompt_add_food(&foods, &mut log),
            "4" => print_report(&log),
            "5" => match log.undo() {
                Some(entry) => println!("Removed: {}", entry.food.name),
                None => println!("There is nothing to undo."),
            },
            "q" => {
                println!("Goodbye! Eat well.");
                break;
            }
            _ => println!("Please choose 1-5 or q."),
        }
    }
}

// ---------------------------------------------------------------------------
// Tests (run with: cargo test)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// A valid CSV line becomes a Food with the right values.
    #[test]
    fn parses_a_csv_line() {
        let food = Food::from_csv_line("Moi moi,Proteins,1 wrap (150 g),220,12,20,10,350").unwrap();
        assert_eq!(food.name, "Moi moi");
        assert_eq!(food.protein_g, 12.0);
        assert_eq!(food.sodium_mg, 350.0);
    }

    /// A line with a missing field is rejected instead of crashing.
    #[test]
    fn rejects_a_short_line() {
        assert!(Food::from_csv_line("Moi moi,Proteins,220").is_err());
    }

    /// Totals are scaled by servings, and undo removes the last entry.
    #[test]
    fn totals_and_undo() {
        let food = Food::from_csv_line("Banana,Fruits,1 medium,105,1.3,27,0.4,1").unwrap();
        let mut log = MealLog::new();
        log.add(food.clone(), 2.0);
        assert_eq!(log.totals()["calories"], 210.0);
        log.add(food, 1.0);
        assert!(log.undo().is_some());
        assert_eq!(log.entries.len(), 1);
    }

    /// Serving input is validated.
    #[test]
    fn validates_servings() {
        assert!(parse_servings("1.5").is_ok());
        assert!(parse_servings("0").is_err());
        assert!(parse_servings("abc").is_err());
        assert!(parse_servings("11").is_err());
    }
}
