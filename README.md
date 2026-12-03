# Overview

I'm a backend developer who works mostly in JavaScript and TypeScript, where memory is managed for me. I wanted to learn Rust because it takes a completely different approach: there's no garbage collector, and the compiler checks who owns each piece of data and how it's borrowed before the program can run. To focus on the language itself, I rebuilt a nutrition tracker I had already written in R, so I could compare how the two languages handle the same problem.

NutriCheck-RS is a console program for tracking what you eat in a day. It loads a list of common Nigerian and Brazilian foods, such as jollof rice, moi moi, egusi soup, feijão and pão de queijo, from a CSV file. You can browse or search the list, add foods with any number of servings, undo the last entry, and see a report comparing your totals for calories, protein, carbohydrates, fat and sodium with daily targets.

To run it, install Rust, open a terminal in the project folder, and run `cargo run`. Then choose from the menu: 1 to show the foods, 2 to search by name, 3 to add a food by its number or name, 4 to view the daily report, 5 to undo the last entry, and q to quit. Run `cargo test` to run the unit tests.

My purpose for writing this software was to learn Rust's ownership and borrowing rules, its structs and `impl` blocks, and its approach to error handling with `Result` and `Option`, on a problem I already understood well.

[Software Demo Video](http://youtube.link.goes.here)

# Development Environment

I wrote the code in Visual Studio Code with the rust-analyzer extension, built and ran it with Cargo, checked it with `cargo clippy`, and used Git and GitHub for version control.

The program is written in Rust (2024 edition) and uses only the standard library, so there are no crates to download. It uses:

* `struct` and `impl` for `Food`, `MealEntry` and `MealLog`
* `Vec` for the food list and the meal log, and `HashMap` for the nutrient totals and daily targets
* String slices (`&str`) to parse each CSV line, and slices of vectors to show only the first few search results
* Borrowing (`&[Food]`, `&MealLog`) for functions that only read data, and mutable borrowing (`&mut MealLog`) for functions that change it
* `Result` and `Option` with `match` to handle bad input and missing files without crashing

# Useful Websites

* [The Rust Programming Language (The Rust Book)](https://doc.rust-lang.org/book/)
* [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
* [Rust Standard Library documentation](https://doc.rust-lang.org/std/)
* [Install Rust (rustup)](https://www.rust-lang.org/tools/install)

# Future Work

* Save the day's meal log to a file and load previous days.
* Let users set their own daily targets and add their own foods.
* Use a CSV crate such as `csv` with `serde` so food names can contain commas.
