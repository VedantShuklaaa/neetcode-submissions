impl Solution {
    pub fn is_palindrome(s: String) -> bool {
        let char: Vec<char> = s.chars().filter(|s| s.is_alphanumeric()).map(|s| s.to_ascii_lowercase()).collect();

        if char.is_empty() {
            return true
        }

        let mut low = 0;
        let mut high = char.len() - 1;

        while low < high {
            if char[low] != char[high] {
                return false
            }

            low += 1;
            high -= 1;
        }

        true
    }
}
