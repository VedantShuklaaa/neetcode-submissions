impl Solution {
    pub fn reverse_string(s: &mut Vec<char>) {
        let mut low = 0;
        let mut high = s.len() - 1;

        while low < high {
            let mut temp = s[low];
            s[low] = s[high];
            s[high] = temp;

            low += 1;
            high -= 1;
        }
    }
}
