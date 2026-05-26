pub fn search_in_chunk(chunk: &[&str], target: &str) -> Vec<String> {
    let result = chunk.iter()
        .filter(|&&c| c.contains(target))
        .map(|c| c.to_string())
        .collect();
    result
}