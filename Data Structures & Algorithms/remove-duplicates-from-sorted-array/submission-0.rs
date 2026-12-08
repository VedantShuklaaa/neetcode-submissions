impl Solution {
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        if nums.is_empty() {
            return 0
        }

        let mut low = 0;

        for high in 1..nums.len() {
            if nums[low] != nums[high] {
                low += 1;
                nums[low] = nums[high]
            }
        }

        (low + 1) as i32
    }
}
