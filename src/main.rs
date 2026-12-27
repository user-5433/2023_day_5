
use std::fs;
use thiserror::Error;

#[derive(Error, Debug)]
enum AlmanacError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid number: {0}")]
    ParseInt(#[from] std::num::ParseIntError),

    #[error("Missing seeds")]
    MissingSeeds,

    #[error("Invalid map")]
    InvalidMap,

    #[error("Invalid mapping")]
    InvalidMapping,

    #[error("No seeds found")]
    NoSeedsFound,
}

fn get_min_location() -> Result<i64, AlmanacError> {
    let content = fs::read_to_string("data.txt")?;
    let content = content.replace("\r\n", "\n");
    
    let paragraphs: Vec<&str> = content
        .split("\n\n")
        .filter(|p| !p.trim().is_empty())
        .collect();

    let (_, seeds_str) = paragraphs[0].split_once(':').ok_or(AlmanacError::MissingSeeds)?;
    let seeds: Vec<i64> = seeds_str
        .split_whitespace()
        .map(|s| s.parse::<i64>())
        .collect::<Result<_, _>>()?;

    let mut min_location: Option<i64> = None;

    for seed in seeds {
        let seed = seed;
        let mut current_val = seed;

        for paragraph in &paragraphs[1..] {
            let (_, data) = paragraph.split_once(':').ok_or(AlmanacError::InvalidMap)?;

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

    min_location.ok_or_else(|| AlmanacError::NoSeedsFound)
}


struct SeedRange {
    min: i64,
    max: i64,
}

struct Mapping {
    dest: i64,
    src: i64,
    len: i64,
}

fn parse_seeds(seeds_str: &str) -> Result<Vec<SeedRange>, AlmanacError> {
    let seeds: Vec<i64> = seeds_str
        .split_whitespace()
        .map(|s| s.parse::<i64>())
        .collect::<Result<_, _>>()?;

    let ranges = seeds
        .as_chunks::<2>().0.iter()
        .map(|pair| SeedRange {
            min: pair[0],
            max: pair[0] + pair[1],
        })
        .collect();

    Ok(ranges)
}

fn parse_mapping(data: &str) -> Result<Vec<Mapping>, AlmanacError> {
    data.trim()
        .lines()
        .map(|line| {
            let nums: Vec<i64> = line
                .split_whitespace()
                .map(|n| n.parse::<i64>())
                .collect::<Result<_, _>>()?;

            if nums.len() != 3 {
                return Err(AlmanacError::InvalidMapping);
            }

            Ok(Mapping {
                dest: nums[0],
                src: nums[1],
                len: nums[2],
            })
        })
        .collect()
}

fn map_range(range: SeedRange, mapping: &Mapping) -> (Vec<SeedRange>, Vec<SeedRange>) {
    let overlap_min = range.min.max(mapping.src);
    let overlap_max = range.max.min(mapping.src + mapping.len);

    if overlap_min >= overlap_max {
        return (vec![], vec![range]);
    }

    let offset = mapping.dest - mapping.src;

    let mapped = vec![SeedRange {
        min: overlap_min + offset,
        max: overlap_max + offset,
    }];

    let mut remaining = Vec::new();

    if range.min < overlap_min {
        remaining.push(SeedRange {
            min: range.min,
            max: overlap_min,
        });
    }

    if overlap_max < range.max {
        remaining.push(SeedRange {
            min: overlap_max,
            max: range.max,
        });
    }

    (mapped, remaining)
}

fn apply_mapping(ranges: Vec<SeedRange>, mappings: &[Mapping]) -> Vec<SeedRange> {
    let mut remaining = ranges;
    let mut mapped = Vec::new();

    for mapping in mappings {
        let mut next_remaining = Vec::new();

        for range in remaining {
            let (new_mapped, new_remaining) = map_range(range, mapping);

            mapped.extend(new_mapped);
            next_remaining.extend(new_remaining);
        }

        remaining = next_remaining;
    }

    mapped.extend(remaining);

    mapped
}

fn get_min_location_2() -> Result<i64, AlmanacError> {
    let content = fs::read_to_string("data.txt")?;
    let content = content.replace("\r\n", "\n");

    let paragraphs: Vec<&str> = content
        .split("\n\n")
        .filter(|p| !p.trim().is_empty())
        .collect();

    let (_, seeds_str) = paragraphs[0]
        .split_once(':')
        .ok_or(AlmanacError::MissingSeeds)?;

    let mut ranges = parse_seeds(seeds_str)?;

    for paragraph in &paragraphs[1..] {
        let (_, data) = paragraph
            .split_once(':')
            .ok_or(AlmanacError::InvalidMap)?;

        let mappings = parse_mapping(data)?;

        ranges = apply_mapping(ranges, &mappings);
    }

    ranges
        .iter()
        .map(|range| range.min)
        .min()
        .ok_or_else(|| AlmanacError::NoSeedsFound)
}


fn main() {
    match get_min_location() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
    match get_min_location_2() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}
