use aoc_2015::day1;
use std::fs;

fn main() {
    let year = 2015;
    let day = 1;

    let input_path = format!("input/{year}/day_{day}.txt");
    let input = fs::read_to_string(input_path).expect("Failed to read input file");

    let input_data = day1::input_generator(&input);
    let p1 = day1::part1(&input_data);
    let p2 = day1::part2(&input_data);

    println!("Year {year} Day {day}");
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
}
