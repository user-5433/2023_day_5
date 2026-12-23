use std::fs;

fn get_min_location() -> Result<i64, Box<dyn std::error::Error>> {
    let content = fs::read_to_string("data.txt")?;
    let content = content.replace("\r\n", "\n");
    
    let paragraphs: Vec<&str> = content
        .split("\n\n")
        .filter(|p| !p.trim().is_empty())
        .collect();

    let (_, seeds_str) = paragraphs[0].split_once(':').ok_or("Missing seeds")?;
    let seeds: Vec<i64> = seeds_str
        .split_whitespace()
        .map(|s| s.parse::<i64>())
        .collect::<Result<_, _>>()?;

    let mut min_location: Option<i64> = None;

    for seed in seeds {
        let mut current_val = seed;

        for paragraph in &paragraphs[1..] {
            let (_, data) = paragraph.split_once(':').ok_or("Invalid map")?;

            for line in data.trim().lines() {
                let nums: Vec<i64> = line
                    .split_whitespace()
                    .map(|n| n.parse::<i64>())
                    .collect::<Result<_, _>>()?;

                let (dest, src, len) = (nums[0], nums[1], nums[2]);

                if src <= current_val && current_val < src + len {
                    current_val = dest + (current_val - src);
                    break;
                }
            }
        }

        min_location = match min_location {
            None => Some(current_val),
            Some(min) => Some(min.min(current_val)),
        };
    }

    min_location.ok_or_else(|| "No seeds found".into())
}


fn main() {
    match get_min_location() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}
