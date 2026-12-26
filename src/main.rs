//! Counts the total number of words in a Hugo site's Markdown posts.
//!
//! Reads Markdown file from `content/posts`, removed YAML front matter,
//! and counts whitespace-delimited words across all posts.
use clap::Parser;
use regex::Regex;
use std::{fs, io, path::Path};

/// Parses command-line arguments for the Hugo word counter.
///
/// The site path is used to locate the `contents/posts` directory,
/// where Markdown files are processed.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path to Hugo site
    #[arg(short, long)]
    site_path: String,
}

/// Relative path to the directory containing Hugo blog postss.
const CONTENT_PATH: &str = "content/posts";

/// Counts the whitespace-delimited words in a Markdown file.
///
/// Removed YAML front matter before counting words.
///
/// # Errors
///
/// Returns an error if the file cannot be read.
fn process_markdown(path: &Path) -> io::Result<usize> {
    let front_matter = Regex::new(r"(?s)^---\r?\n.*?\r?\n---\r?\n").unwrap();

    let markdown = fs::read_to_string(path)?;
    let content = front_matter.replace(&markdown, "");
    Ok(content.split_whitespace().count())
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    let blog_path = args.site_path;
    let post_path = format!("{blog_path}/{CONTENT_PATH}");
    println!("Post path: {}", post_path);

    let mut word_count = 0;
    for entry in fs::read_dir(post_path)? {
        let entry = entry;
        let path = entry?.path();

        if path.extension().is_some_and(|ext| ext == "md") {
            let count = process_markdown(&path)?;
            word_count += count;
        }
    }
    println!("\nTotal word count: {word_count}");
    Ok(())
}
