use std::collections::HashSet;

pub fn unique_elements(vec: Vec<i32>) -> HashSet<i32> {
    vec.into_iter().collect()
}

fn main() {
    let unique_word = "stone";
    // print!("{:?}", unique_word);

    let words = vec!["stone", "tones", "banana", "tons", "notes", "Seton"];

    fn characters_sorted(s: &str) -> Vec<char> {
        let mut chars: Vec<char> = s.to_lowercase().chars().collect();
        chars.sort_unstable();
        chars
    }

    for word in &words {
        if characters_sorted(word) == characters_sorted(unique_word)
            && word.to_lowercase() != unique_word.to_lowercase()
        {
            println!("{:?} is an anagram", word);
        }
    }
}
