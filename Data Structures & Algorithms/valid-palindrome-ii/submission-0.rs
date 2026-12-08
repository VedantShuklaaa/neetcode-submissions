impl Solution {
    pub fn valid_palindrome(s: String) -> bool {
        let char: Vec<char> = s.chars().filter(|s| s.is_alphanumeric()).map(|s| s.to_ascii_lowercase()).collect();

        if char.is_empty() {
            return true
        }

        let mut low = 0;
        let mut high = char.len() - 1;

        while low < high {
    if char[low] != char[high] {
        return Self::is_palindrome(&char, low + 1, high)
            || Self::is_palindrome(&char, low, high - 1);
    }

    low += 1;
    high -= 1;
}

true
    }

    pub fn is_palindrome(char: &Vec<char>, mut low: usize, mut high: usize) -> bool {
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
