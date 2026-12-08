impl Solution {
    pub fn num_rescue_boats(people: Vec<i32>, limit: i32) -> i32 {
        let mut nums = people;
        nums.sort();
        let mut low = 0;
        let mut high = nums.len() - 1;

        let mut ans = 0;

        while low <= high {
            if nums[low] + nums[high] <= limit {
                low += 1;
            }

            ans += 1;

            if high == 0 {
                break;
            }
            high -= 1;
        }

        ans
    }
}
