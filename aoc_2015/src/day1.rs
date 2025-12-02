pub fn input_generator(input: &str) -> Vec<i32> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

pub fn part1(data: &[i32]) -> i32 {
    data.iter().sum()
}

pub fn part2(data: &[i32]) -> i32 {
    data.iter().product()
}
