use std::fs;
use std::path::Path;

fn get_session_cookie() -> Option<String> {
    if let Ok(token) = std::env::var("AOC_SESSION") {
        let trimmed = token.trim().to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    if let Ok(token) = std::env::var("SESSION") {
        let trimmed = token.trim().to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    for session_path in [".session", "src/.session"] {
        if let Ok(content) = fs::read_to_string(session_path) {
            let trimmed = content.trim().to_string();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    for env_path in [".env", "src/.env"] {
        if let Ok(content) = fs::read_to_string(env_path) {
            for line in content.lines() {
                let line = line.trim();
                if let Some(rest) = line.strip_prefix("AOC_SESSION=") {
                    let val = rest.trim().trim_matches('"').trim_matches('\'').trim();
                    if !val.is_empty() {
                        return Some(val.to_string());
                    }
                } else if let Some(rest) = line.strip_prefix("SESSION=") {
                    let val = rest.trim().trim_matches('"').trim_matches('\'').trim();
                    if !val.is_empty() {
                        return Some(val.to_string());
                    }
                }
            }
        }
    }
    None
}

fn download_input(year: u16, day: u8) -> Result<String, String> {
    let session = match get_session_cookie() {
        Some(token) => token,
        None => {
            return Err(format!(
                "Advent of Code session token not found.\n\
                To download puzzle inputs automatically:\n\
                - Set AOC_SESSION environment variable (or SESSION)\n\
                - Or create a .session or .env file with AOC_SESSION=<your_session_cookie>\n\
                Alternatively, place your puzzle input file at 'inputs/aoc_{year}/day_{day}.txt'."
            ));
        }
    };

    let url = format!("https://adventofcode.com/{year}/day/{day}/input");
    let response = ureq::get(&url)
        .set("User-Agent", "Advent_of_code_rust input fetcher")
        .set("Cookie", &format!("session={session}"))
        .call();

    match response {
        Ok(resp) => {
            let body = resp
                .into_string()
                .map_err(|e| format!("Failed to read response body from {url}: {e}"))?;

            if body.contains("Please log in to get your puzzle input")
                || body.contains("Puzzle inputs differ by user")
            {
                return Err(format!(
                    "Advent of Code session cookie is invalid or expired.\n\
                    Please update your AOC_SESSION token or manually create 'inputs/aoc_{year}/day_{day}.txt'."
                ));
            }

            Ok(body)
        }
        Err(ureq::Error::Status(code, resp)) => {
            let error_body = resp.into_string().unwrap_or_default();
            if code == 400 || error_body.contains("Please log in") || error_body.contains("Puzzle inputs differ") {
                Err(format!(
                    "Failed to fetch input from {url} (HTTP {code}).\n\
                    The session cookie may be invalid or expired.\n\
                    Please check your AOC_SESSION token or manually create 'inputs/aoc_{year}/day_{day}.txt'."
                ))
            } else {
                Err(format!(
                    "Failed to fetch input from {url} (HTTP {code}): {error_body}"
                ))
            }
        }
        Err(ureq::Error::Transport(e)) => {
            Err(format!("Network error while fetching input from {url}: {e}"))
        }
    }
}

fn is_file_exists(path: &str) -> bool {
    Path::new(path).exists()
}

pub fn fetch_input(year: u16, day: u8) -> String {
    let dir_path = format!("inputs/aoc_{year}");
    let file_path = format!("{dir_path}/day_{day}.txt");

    if is_file_exists(&file_path) {
        fs::read_to_string(&file_path).unwrap_or_else(|e| panic!("Failed to read file {file_path}: {e}"))
    } else {
        let content = download_input(year, day).unwrap_or_else(|e| panic!("{e}"));
        if let Err(e) = fs::create_dir_all(&dir_path) {
            panic!("Failed to create directory {dir_path}: {e}");
        }
        if let Err(e) = fs::write(&file_path, &content) {
            panic!("Failed to write input to {file_path}: {e}");
        }
        content
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_file_exists() {
        assert!(is_file_exists("inputs/aoc_2015/day_1.txt"));
        assert!(!is_file_exists("inputs/aoc_2015/non_existent_file.txt"));
    }

    #[test]
    fn test_fetch_existing_input() {
        let input = fetch_input(2015, 1);
        let expected = fs::read_to_string("inputs/aoc_2015/day_1.txt").unwrap();
        assert_eq!(input, expected);
    }
}