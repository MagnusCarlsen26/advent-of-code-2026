pub fn to_list<T: std::str::FromStr>(
    text: &str
) -> Result<Vec<T>,T::Err> {

    text.lines()
        .map(|line| line.parse::<T>())
        .collect()

}
