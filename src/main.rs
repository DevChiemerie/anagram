use std::collections::HashSet;
use std::io;

fn main() {
    // Prompt the user to enter a unique word
    println!("Enter a unique word:");
    let mut unique_word = String::new();
    io::stdin()
        .read_line(&mut unique_word)
        .expect("Failed to read line");
    let unique_word = unique_word.trim();

    // Sample list of words to check for anagrams
    let mut words = String::new();
    println!("Enter words to check for anagrams (separated by spaces):");
    io::stdin()
        .read_line(&mut words)
        .expect("Failed to read line");
    words = words.trim().to_string();
    let words: Vec<&str> = words.split_whitespace().collect();

    // Function to sort characters of a string
    fn characters_sorted(s: &str) -> Vec<char> {
        let mut chars: Vec<char> = s.to_lowercase().chars().collect();
        chars.sort_unstable();
        chars
    }

    let mut found_anagram = false;

    let mut seen = HashSet::new();

    for word in &words {
        if characters_sorted(word) == characters_sorted(unique_word)
            && word.to_lowercase() != unique_word.to_lowercase()
        {
            if seen.insert(word.to_lowercase()) {
                found_anagram = true;
                println!("{:?} is an anagram", word);
            }
        }
    }

    if !found_anagram {
        println!("No anagrams found");
    }
}
