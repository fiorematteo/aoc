enum State {
    Normal,
    Skip,
    Garbage,
    GarbageSkip,
}

#[aoc(day9, part1)]
pub fn part1(input: &str) -> u32 {
    let mut state = State::Normal;
    let mut stream = input.chars();
    let mut depth = 0;
    let mut total_score = 0;
    while let Some(c) = stream.next() {
        state = match (state, c) {
            (State::Normal, '{') => {
                depth += 1;
                State::Normal
            }
            (State::Normal, '}') => {
                total_score += depth;
                depth -= 1;
                State::Normal
            }
            (State::Normal, '<') => State::Garbage,
            (State::Normal, '!') => State::Skip,
            (State::Normal, _) => State::Normal,
            (State::Skip, _) => State::Normal,
            (State::Garbage, '!') => State::GarbageSkip,
            (State::Garbage, '>') => State::Normal,
            (State::Garbage, _) => State::Garbage,
            (State::GarbageSkip, _) => State::Garbage,
        };
    }
    total_score
}

#[aoc(day9, part2)]
pub fn part2(input: &str) -> i32 {
    let mut state = State::Normal;
    let mut stream = input.chars();
    let mut total_score = 0;
    while let Some(c) = stream.next() {
        state = match (state, c) {
            (State::Normal, '{') => State::Normal,
            (State::Normal, '}') => State::Normal,
            (State::Normal, '<') => State::Garbage,
            (State::Normal, '!') => State::Skip,
            (State::Normal, _) => State::Normal,
            (State::Skip, _) => State::Normal,
            (State::Garbage, '!') => State::GarbageSkip,
            (State::Garbage, '>') => State::Normal,
            (State::Garbage, _) => {
                total_score += 1;
                State::Garbage
            }
            (State::GarbageSkip, _) => State::Garbage,
        };
    }
    total_score
}

#[cfg(test)]
mod tests {
    #[test]
    fn part1() {
        let input = "{}";
        assert_eq!(super::part1(input), 1);
        let input = "{{{}}}";
        assert_eq!(super::part1(input), 6);
        let input = "{{<!>},{<!>},{<!>},{<a>}}";
        assert_eq!(super::part1(input), 3);

        // {{{}}}, 3 groups.
        // {{},{}}, also 3 groups.
        // {{{},{},{{}}}}, 6 groups.
    }
}
