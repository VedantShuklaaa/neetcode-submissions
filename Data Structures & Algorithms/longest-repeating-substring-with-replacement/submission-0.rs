
impl Solution {
    pub fn character_replacement(s: String, k: i32) -> i32 {
        let chars: Vec<char> = s.chars().collect();

        let mut freq = [0; 26];
        let mut left = 0;
        let mut max_freq = 0;
        let mut max_len = 0;

        for right in 0..chars.len() {
            let idx = (chars[right] as usize) - ('A' as usize);
            freq[idx] += 1;

            max_freq = max_freq.max(freq[idx]);

            while (right - left + 1) - max_freq > k as usize {
                let left_idx = (chars[left] as usize) - ('A' as usize);
                freq[left_idx] -= 1;
                left += 1;
            }

            max_len = max_len.max(right - left + 1);
        }

        max_len as i32
    }
}
