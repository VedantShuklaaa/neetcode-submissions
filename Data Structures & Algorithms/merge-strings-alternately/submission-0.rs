impl Solution {
    pub fn merge_alternately(word1: String, word2: String) -> String {
        return word1
        .chars()
        .zip(word2.chars())
        .flat_map(|(a, b)| [a, b])
        .chain(word1.chars().skip(word2.chars().count()))
        .chain(word2.chars().skip(word1.chars().count()))
        .collect()
    }
}
