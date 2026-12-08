impl Solution {
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        let mut low = 0;
        let mut high = numbers.len() - 1;

        while low < high {
            let mid = low + (high - low) / 2;
            if numbers[low] + numbers[high] < target {
                low += 1;
            } else if numbers[low] + numbers[high] > target {
                high -= 1;
            } else {
                return vec![low as i32 + 1, high as i32 + 1]
            }
        }

        vec![]
    }
}
