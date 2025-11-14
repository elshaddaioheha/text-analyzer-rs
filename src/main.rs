use clap::Parser;
use regex::Regex;
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

/// A high-speed text analyzer for sermons, lectures, and study notes.
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Args {
    /// Path to the text file to analyze
    #[clap(parse(from_os_str))]
    file_path: PathBuf,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    
    println!("Analyzing file: {:?}...", args.file_path);

    // --- 1. Read File Content ---
    let content = fs::read_to_string(&args.file_path)
        .map_err(|e| format!("Failed to read file {:?}: {}", args.file_path, e))?;

    if content.is_empty() {
        println!("File is empty. No analysis to perform.");
        return Ok(());
    }

    // --- 2. Perform Basic Analysis ---
    let word_count = content.split_whitespace().count();
    let char_count = content.chars().count();
    
    println!("\n--- Basic Statistics ---");
    println!("  Word Count: {}", word_count);
    println!("  Character Count: {}", char_count);
    println!("------------------------\n");


    // --- 3. Find Scripture References (Regex) ---
    // This regex is a starting point. It's complex!
    // It tries to match patterns like "1 John 3:16" or "John 3:16-18" or "Genesis 1:1"
    let scripture_regex = Regex::new(
        r"(?i)\b(\d\s)?[A-Za-z]+(\s[A-Za-z]+)?\s\d{1,3}:\d{1,3}([-–]\d{1,3})?\b"
    )?;

    let mut references = Vec::new();
    for cap in scripture_regex.captures_iter(&content) {
        references.push(cap[0].to_string());
    }

    if !references.is_empty() {
        println!("--- Scripture References Found ({}) ---", references.len());
        for (i, reference) in references.iter().enumerate() {
            println!("  {}. {}", i + 1, reference);
        }
        println!("--------------------------------------\n");
    } else {
        println!("--- No Scripture References Found ---");
    }

    // --- 4. Find Top 5 Most Common Words ---
    // A simple word frequency counter
    let mut word_frequencies = HashMap::new();
    // Simple filter for common "stop words". You could expand this list.
    let stop_words = ["the", "a", "an", "is", "in", "to", "and", "of", "it", "that", "for", "you", "was", "with", "as", "be", "on", "i", "his", "her", "he", "she", "we", "they", "but", "not", "at", "from", "by", "or"];

    for word in content.split_whitespace() {
        // Normalize word: lowercase and remove punctuation
        let cleaned_word = word.to_lowercase().replace(|c: char| !c.is_alphanumeric(), "");
        
        if !cleaned_word.is_empty() && !stop_words.contains(&cleaned_word.as_str()) {
            *word_frequencies.entry(cleaned_word).or_insert(0) += 1;
        }
    }

    // Sort the frequencies
    let mut sorted_frequencies: Vec<_> = word_frequencies.into_iter().collect();
    sorted_frequencies.sort_by(|a, b| b.1.cmp(&a.1));

    println!("--- Top 5 Key Themes (Word Frequency) ---");
    for (word, count) in sorted_frequencies.iter().take(5) {
        println!("  - \"{}\" ({} times)", word, count);
    }
    println!("-----------------------------------------\n");

    println!("Analysis complete.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_count() {
        let content = "This is a test sentence with multiple words.";
        let word_count = content.split_whitespace().count();
        assert_eq!(word_count, 8);
    }

    #[test]
    fn test_character_count() {
        let content = "Hello";
        let char_count = content.chars().count();
        assert_eq!(char_count, 5);
    }

    #[test]
    fn test_scripture_reference_detection() {
        let content = "Read John 3:16 and also 1 John 3:16-18 for context.";
        let scripture_regex = Regex::new(
            r"(?i)\b(\d\s)?[A-Za-z]+(\s[A-Za-z]+)?\s\d{1,3}:\d{1,3}([-–]\d{1,3})?\b"
        ).unwrap();
        
        let mut references = Vec::new();
        for cap in scripture_regex.captures_iter(content) {
            references.push(cap[0].to_string());
        }
        
        assert!(references.len() >= 2);
        assert!(references.iter().any(|r| r.contains("John 3:16")));
    }

    #[test]
    fn test_word_frequency_excludes_stop_words() {
        let content = "the the the a a is in";
        let stop_words = ["the", "a", "an", "is", "in", "to", "and", "of"];
        let mut word_frequencies = HashMap::new();

        for word in content.split_whitespace() {
            let cleaned_word = word.to_lowercase().replace(|c: char| !c.is_alphanumeric(), "");
            if !cleaned_word.is_empty() && !stop_words.contains(&cleaned_word.as_str()) {
                *word_frequencies.entry(cleaned_word).or_insert(0) += 1;
            }
        }

        assert_eq!(word_frequencies.len(), 0);
    }
}

