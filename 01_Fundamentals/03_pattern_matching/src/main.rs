mod matching_enums;
mod matching_numbers;
mod matching_structures;
mod matching_tuples;
mod matching_with_guards;
mod while_let;

fn main() {
    matching_numbers::run();
    matching_tuples::run();
    matching_enums::run();
    matching_structures::run();
    matching_with_guards::run();
    while_let::run();
}

/*
    Quick reference

        Syntax	                Purpose

        match value {}	        Match multiple patterns
        _	                    Match anything
        Some(x)	                Match and extract enum data
        A | B	                Match either pattern
        0..=10	                Match inclusive range
        if let	                Match one pattern
        while let	            Loop while pattern matches
        ..	                    Ignore remaining fields
        n if condition	        Match with an additional condition
*/
